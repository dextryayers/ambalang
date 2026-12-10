//! Borrow checker untuk `pinjam`.
//!
//! Aturan yang ditegakkan secara leksikal:
//! - pinjaman bersama (`pinjam x`) boleh berbagi, pinjaman muwani
//!   (`pinjam muwani x`) eksklusif;
//! - variabel asal tidak boleh ditulis selama ada pinjaman aktif, dan tidak
//!   boleh dibaca selama ada pinjaman muwani aktif;
//! - pinjaman berumur sampai variabel pemiliknya keluar dari scope;
//!   pinjaman sementara berakhir di akhir statement;
//! - pinjaman wajib berumur lebih pendek dari pemiliknya.
//!
//! Nilai heap biasa tetap dikelola runtime (arena), jadi tidak perlu move
//! semantics. Pointer mentah tidak ikut pemeriksaan ini; ia hanya boleh
//! muncul di blok `baku` (diperiksa oleh type checker).

use crate::ast::*;
use crate::error::{Diag, Result};
use crate::program::Program;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone)]
struct VarState {
    mutable: bool,
}

struct Scope {
    id: usize,
    /// Variabel scope; scope global nganggo `Arc` sing dibagi, dudu disalin
    /// kanggo saben fungsi.
    vars: Arc<HashMap<String, VarState>>,
}

#[derive(Clone)]
struct BorrowRec {
    id: usize,
    root_scope: usize,
    root: String,
    mutable: bool,
    owner: Option<(usize, String)>,
    stamp: usize,
}

struct Meta {
    rec_id: usize,
    root_scope: usize,
}

/// Pilihan badan sing dhuwur-siji: fungsi utawa metode, kanthi referensi
/// (ora cloning). `usize` pisanan minangka ID modul.
type BodySel<'a> = (usize, Vec<(String, Span)>, &'a [Stmt]);

pub fn check_program(program: &Program) -> Result<()> {
    let mut checker = BorrowChecker::new(program);
    checker.check_all()
}

struct BorrowChecker<'a> {
    program: &'a Program,
    scopes: Vec<Scope>,
    parents: HashMap<usize, Option<usize>>,
    next_scope: usize,
    borrows: Vec<BorrowRec>,
    next_rec: usize,
    stamp: usize,
    module: usize,
    /// Variabel global saben modul, dibangun pisan; dibagi kanthi `Arc`.
    module_globals: Vec<Arc<HashMap<String, VarState>>>,
}

impl<'a> BorrowChecker<'a> {
    fn new(program: &'a Program) -> Self {
        BorrowChecker {
            program,
            scopes: Vec::new(),
            parents: HashMap::new(),
            next_scope: 1,
            borrows: Vec::new(),
            next_rec: 1,
            stamp: 0,
            module: 0,
            module_globals: Vec::new(),
        }
    }

    fn err(&self, span: Span, msg: impl Into<String>) -> Diag {
        Diag::at(span, msg).with_path(self.program.module_path(self.module))
    }

    fn check_all(&mut self) -> Result<()> {
        let program: &'a Program = self.program;
        // Variabel global saben modul dibangun pisan (dudu disalin kanggo
        // saben fungsi); scope global fungsi-fungsi nganggo `Arc` sing padha.
        self.module_globals = program
            .modules
            .iter()
            .map(|m| {
                let mut vars = HashMap::new();
                for item in &m.ast.items {
                    if let ItemKind::Stmt(Stmt {
                        kind: StmtKind::VarDecl { name, mutable, .. },
                        ..
                    }) = &item.kind
                    {
                        vars.insert(name.clone(), VarState { mutable: *mutable });
                    }
                }
                Arc::new(vars)
            })
            .collect();

        for mid in 0..program.modules.len() {
            self.module = mid;
            self.reset_with_globals(mid);
            for item in &program.modules[mid].ast.items {
                if let ItemKind::Stmt(stmt) = &item.kind {
                    if let StmtKind::VarDecl { name, init, .. } = &stmt.kind {
                        if let Some(init) = init {
                            self.stamp = 1;
                            let meta = self.expr(init)?;
                            if let Some(meta) = meta {
                                self.attach(meta, 0, name, stmt.span)?;
                            }
                            self.borrows.retain(|b| b.owner.is_some());
                        }
                    } else {
                        self.stmt(stmt)?;
                    }
                }
            }
        }

        // Isi fungsi dan metode (referensi, ora cloning badan).
        let mut bodies: Vec<BodySel<'a>> = Vec::new();
        for mid in 0..program.modules.len() {
            for item in &program.modules[mid].ast.items {
                match &item.kind {
                    ItemKind::Function(f) => {
                        bodies.push((
                            mid,
                            f.params
                                .iter()
                                .map(|p| (p.name.clone(), p.span))
                                .collect(),
                            f.body.as_slice(),
                        ));
                    }
                    ItemKind::Class(c) => {
                        for m in &c.methods {
                            bodies.push((
                                mid,
                                m.params
                                    .iter()
                                    .map(|p| (p.name.clone(), p.span))
                                    .collect(),
                                m.body.as_slice(),
                            ));
                        }
                    }
                    _ => {}
                }
            }
        }
        for (mid, params, body) in bodies {
            self.module = mid;
            self.reset_with_globals(mid);
            self.push_scope();
            for (name, span) in &params {
                self.declare(name, false, *span)?;
            }
            for stmt in body {
                self.stmt(stmt)?;
            }
            self.pop_scope();
        }
        Ok(())
    }

    fn reset_with_globals(&mut self, mid: usize) {
        self.scopes.clear();
        self.borrows.clear();
        self.parents.clear();
        self.parents.insert(0, None);
        let vars = match self.module_globals.get(mid) {
            Some(v) => Arc::clone(v),
            None => Arc::new(HashMap::new()),
        };
        self.scopes.push(Scope { id: 0, vars });
        self.next_scope = 1;
        self.next_rec = 1;
        self.stamp = 0;
    }

    fn push_scope(&mut self) {
        let parent = self.scopes.last().map(|s| s.id);
        let id = self.next_scope;
        self.next_scope += 1;
        self.parents.insert(id, parent);
        self.scopes.push(Scope {
            id,
            vars: Arc::new(HashMap::new()),
        });
    }

    fn pop_scope(&mut self) {
        if let Some(scope) = self.scopes.pop() {
            let id = scope.id;
            self.borrows
                .retain(|b| !matches!(&b.owner, Some((oid, _)) if *oid == id));
        }
    }

    fn current_scope_id(&self) -> usize {
        self.scopes.last().map(|s| s.id).unwrap_or(0)
    }

    fn declare(&mut self, name: &str, mutable: bool, span: Span) -> Result<()> {
        let no_scope = self.err(span, "scope ora ana");
        let scope = self.scopes.last_mut().ok_or(no_scope)?;
        let vars = Arc::make_mut(&mut scope.vars);
        if vars.contains_key(name) {
            return Err(self.err(span, format!("variabel '{}' dobel ing scope iki", name)));
        }
        vars.insert(name.to_string(), VarState { mutable });
        Ok(())
    }

    fn lookup(&self, name: &str) -> Option<(usize, bool)> {
        for scope in self.scopes.iter().rev() {
            if let Some(v) = scope.vars.get(name) {
                return Some((scope.id, v.mutable));
            }
        }
        None
    }

    fn is_ancestor_or_same(&self, ancestor: usize, scope: usize) -> bool {
        let mut cur = Some(scope);
        while let Some(id) = cur {
            if id == ancestor {
                return true;
            }
            cur = self.parents.get(&id).copied().flatten();
        }
        false
    }

    fn root_of(&self, expr: &Expr) -> Option<String> {
        match &expr.kind {
            ExprKind::Ident(name) => Some(name.clone()),
            ExprKind::Field { object, .. } => self.root_of(object),
            ExprKind::Index { object, .. } => self.root_of(object),
            _ => None,
        }
    }

    fn ensure_readable(&self, scope: usize, name: &str, span: Span) -> Result<()> {
        for b in &self.borrows {
            if b.root_scope == scope && b.root == name && b.mutable {
                return Err(self.err(
                    span,
                    format!("'{}' lagi dipinjam muwani; ora kena dibaca", name),
                ));
            }
        }
        Ok(())
    }

    fn ensure_writable(&self, scope: usize, name: &str, span: Span) -> Result<()> {
        for b in &self.borrows {
            if b.root_scope == scope && b.root == name {
                return Err(self.err(
                    span,
                    format!("'{}' lagi dipinjam; ora kena ditulisi", name),
                ));
            }
        }
        Ok(())
    }

    fn release_owned_by(&mut self, scope: usize, name: &str) {
        self.borrows
            .retain(|b| !matches!(&b.owner, Some((s, n)) if *s == scope && n == name));
    }

    fn attach(&mut self, meta: Meta, owner_scope: usize, owner: &str, span: Span) -> Result<()> {
        if !self.is_ancestor_or_same(meta.root_scope, owner_scope) {
            return Err(self.err(
                span,
                "pinjaman uripe luwih dawa tinimbang pemilik asalé",
            ));
        }
        if let Some(rec) = self.borrows.iter_mut().find(|b| b.id == meta.rec_id) {
            rec.owner = Some((owner_scope, owner.to_string()));
            Ok(())
        } else {
            Err(self.err(span, "pinjaman ora ditemokake"))
        }
    }

    fn stmt(&mut self, stmt: &Stmt) -> Result<()> {
        self.stamp += 1;
        let stamp = self.stamp;
        let result = self.stmt_inner(stmt);
        self.borrows
            .retain(|b| b.owner.is_some() || b.stamp != stamp);
        result
    }

    fn block(&mut self, stmts: &[Stmt]) -> Result<()> {
        self.push_scope();
        let mut result = Ok(());
        for stmt in stmts {
            result = self.stmt(stmt);
            if result.is_err() {
                break;
            }
        }
        self.pop_scope();
        result
    }

    fn stmt_inner(&mut self, stmt: &Stmt) -> Result<()> {
        match &stmt.kind {
            StmtKind::VarDecl {
                mutable,
                name,
                init,
                ..
            } => {
                let meta = match init {
                    Some(e) => self.expr(e)?,
                    None => None,
                };
                self.declare(name, *mutable, stmt.span)?;
                if let Some(meta) = meta {
                    let scope = self.current_scope_id();
                    if let ExprKind::Borrow { .. } = &init.as_ref().unwrap().kind {
                        self.attach(meta, scope, name, stmt.span)?;
                    }
                }
                Ok(())
            }
            StmtKind::Destructure {
                mutable,
                init,
                targets,
            } => {
                self.check_expr(init)?;
                for (_, name) in targets {
                    self.declare(name, *mutable, stmt.span)?;
                }
                Ok(())
            }
            StmtKind::Block(body) | StmtKind::Baku(body) => self.block(body),
            StmtKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                self.check_expr(cond)?;
                self.block(then_branch)?;
                if let Some(else_branch) = else_branch {
                    self.stmt(else_branch)?;
                }
                Ok(())
            }
            StmtKind::While { cond, body } => {
                self.check_expr(cond)?;
                self.block(body)
            }
            StmtKind::DoUntil { cond, body } => {
                self.block(body)?;
                self.check_expr(cond)
            }
            StmtKind::ForEach {
                key,
                value,
                iterable,
                body,
            } => {
                self.check_expr(iterable)?;
                self.push_scope();
                let mut result = Ok(());
                if let Some(k) = key {
                    result = self.declare(k, false, stmt.span);
                }
                if result.is_ok() {
                    result = self.declare(value, false, stmt.span);
                }
                if result.is_ok() {
                    for s in body {
                        result = self.stmt(s);
                        if result.is_err() {
                            break;
                        }
                    }
                }
                self.pop_scope();
                result
            }
            StmtKind::Return(expr) => {
                if let Some(e) = expr {
                    self.check_expr(e)?;
                }
                Ok(())
            }
            StmtKind::Try {
                body,
                catch,
                finally,
            } => {
                self.block(body)?;
                if let Some(c) = catch {
                    self.push_scope();
                    let mut result = Ok(());
                    if let Some(binding) = &c.binding {
                        result = self.declare(binding, false, stmt.span);
                    }
                    if result.is_ok() {
                        for s in &c.body {
                            result = self.stmt(s);
                            if result.is_err() {
                                break;
                            }
                        }
                    }
                    self.pop_scope();
                    result?;
                }
                if let Some(f) = finally {
                    self.block(f)?;
                }
                Ok(())
            }
            StmtKind::Throw(e) | StmtKind::Fatal(e) | StmtKind::Gas(e) => {
                self.check_expr(e)?;
                Ok(())
            }
            StmtKind::Match { value, arms, default } => {
                self.check_expr(value)?;
                for arm in arms {
                    if let Some(guard) = &arm.guard {
                        self.check_expr(guard)?;
                    }
                    self.block(&arm.body)?;
                }
                if let Some(d) = default {
                    self.block(d)?;
                }
                Ok(())
            }
            StmtKind::Exit(expr) => {
                if let Some(e) = expr {
                    self.check_expr(e)?;
                }
                Ok(())
            }
            StmtKind::Break
            | StmtKind::Continue
            | StmtKind::BreakLabel(_)
            | StmtKind::ContinueLabel(_) => Ok(()),
            StmtKind::Labeled { body, .. } => self.stmt(body),
            StmtKind::Expr(e) => {
                self.check_expr(e)?;
                Ok(())
            }
        }
    }

    fn check_lvalue_parts(&mut self, expr: &Expr) -> Result<()> {
        match &expr.kind {
            ExprKind::Ident(_) => Ok(()),
            ExprKind::Index { object, index } => {
                self.check_expr(index)?;
                self.check_lvalue_parts(object)
            }
            ExprKind::Field { object, .. } => self.check_lvalue_parts(object),
            _ => {
                self.check_expr(expr)?;
                Ok(())
            }
        }
    }

    fn expr(&mut self, expr: &Expr) -> Result<Option<Meta>> {
        match &expr.kind {
            ExprKind::Borrow { mutable, expr: inner } => {
                let Some(root) = self.root_of(inner) else {
                    return Ok(None);
                };
                let Some((root_scope, root_mutable)) = self.lookup(&root) else {
                    return Ok(None);
                };
                if *mutable && !root_mutable {
                    return Err(self.err(
                        expr.span,
                        format!("'{}' iku saklek, ora kena dipinjam muwani", root),
                    ));
                }
                for b in &self.borrows {
                    if b.root_scope == root_scope && b.root == root {
                        if *mutable || b.mutable {
                            return Err(self.err(
                                expr.span,
                                format!("'{}' wis dipinjam; konflik pinjaman", root),
                            ));
                        }
                    }
                }
                self.check_lvalue_parts(inner)?;
                let id = self.next_rec;
                self.next_rec += 1;
                self.borrows.push(BorrowRec {
                    id,
                    root_scope,
                    root: root.clone(),
                    mutable: *mutable,
                    owner: None,
                    stamp: self.stamp,
                });
                Ok(Some(Meta { rec_id: id, root_scope }))
            }
            ExprKind::Assign { op, target, value } => {
                self.check_assign(*op, target, value)?;
                Ok(None)
            }
            _ => {
                self.check_expr_inner(expr)?;
                Ok(None)
            }
        }
    }

    fn check_assign(&mut self, _op: AssignOp, target: &Expr, value: &Expr) -> Result<()> {
        match &target.kind {
            ExprKind::Ident(name) => {
                let direct = matches!(value.kind, ExprKind::Borrow { .. });
                let key = self.lookup(name);
                if direct {
                    if let Some((scope, _)) = key {
                        self.release_owned_by(scope, name);
                    }
                    let meta = self.expr(value)?;
                    if let Some(meta) = meta {
                        if let Some((scope, _)) = key {
                            self.attach(meta, scope, name, target.span)?;
                        }
                    }
                    return Ok(());
                }
                self.check_expr(value)?;
                if let Some((scope, _)) = key {
                    // Menimpa variabel referensi melepaskan pinjaman lama.
                    let owns = self
                        .borrows
                        .iter()
                        .any(|b| matches!(&b.owner, Some((s, n)) if *s == scope && n == name));
                    if owns {
                        self.release_owned_by(scope, name);
                    } else {
                        self.ensure_writable(scope, name, target.span)?;
                    }
                }
                Ok(())
            }
            ExprKind::Index { object, index } => {
                self.check_expr(object)?;
                self.check_expr(index)?;
                self.check_expr(value)?;
                if let Some(root) = self.root_of(target) {
                    if let Some((scope, _)) = self.lookup(&root) {
                        self.ensure_writable(scope, &root, target.span)?;
                    }
                }
                Ok(())
            }
            ExprKind::Field { object, .. } => {
                self.check_expr(object)?;
                self.check_expr(value)?;
                if let Some(root) = self.root_of(target) {
                    let is_local_root = self.lookup(&root).is_some();
                    if is_local_root {
                        if let Some((scope, _)) = self.lookup(&root) {
                            self.ensure_writable(scope, &root, target.span)?;
                        }
                    }
                }
                Ok(())
            }
            _ => {
                self.check_expr(target)?;
                self.check_expr(value)
            }
        }
    }

    fn check_expr(&mut self, expr: &Expr) -> Result<()> {
        self.expr(expr)?;
        Ok(())
    }

    fn check_expr_inner(&mut self, expr: &Expr) -> Result<()> {
        match &expr.kind {
            ExprKind::Null
            | ExprKind::Bool(_)
            | ExprKind::Int(_)
            | ExprKind::Float(_)
            | ExprKind::Text(_) => Ok(()),
            ExprKind::Ident(name) => {
                if let Some((scope, _)) = self.lookup(name) {
                    self.ensure_readable(scope, name, expr.span)?;
                }
                Ok(())
            }
            ExprKind::This => Ok(()),
            ExprKind::Array(items) => {
                for item in items {
                    self.check_expr(item)?;
                }
                Ok(())
            }
            ExprKind::Object(entries) => {
                for (_, value) in entries {
                    self.check_expr(value)?;
                }
                Ok(())
            }
            ExprKind::ListComp {
                element,
                key,
                value,
                iterable,
                guard,
            } => {
                self.check_expr(iterable)?;
                self.push_scope();
                let mut result = Ok(());
                if let Some(k) = key {
                    result = self.declare(k, false, expr.span);
                }
                if result.is_ok() {
                    result = self.declare(value, false, expr.span);
                }
                if result.is_ok() {
                    if let Some(g) = guard {
                        result = self.check_expr(g);
                    }
                }
                if result.is_ok() {
                    result = self.check_expr(element);
                }
                self.pop_scope();
                result
            }
            ExprKind::ObjectComp {
                key,
                value,
                key_var,
                value_var,
                iterable,
                guard,
            } => {
                self.check_expr(iterable)?;
                self.push_scope();
                let mut result = self.declare(key_var, false, expr.span);
                if result.is_ok() {
                    result = self.declare(value_var, false, expr.span);
                }
                if result.is_ok() {
                    if let Some(g) = guard {
                        result = self.check_expr(g);
                    }
                }
                if result.is_ok() {
                    result = self.check_expr(key);
                }
                if result.is_ok() {
                    result = self.check_expr(value);
                }
                self.pop_scope();
                result
            }
            ExprKind::Cangkeman(body) => {
                for branch in body {
                    let lambda = Expr {
                        kind: ExprKind::Lambda {
                            params: Vec::new(),
                            ret_type: None,
                            body: vec![branch.clone()],
                        },
                        span: branch.span,
                    };
                    self.check_expr(&lambda)?;
                }
                Ok(())
            }
            ExprKind::Lambda { params, body, .. } => {
                // Capture by value: saben variabel sing katon disalin menyang
                // scope anyar, mula tulisan ing lambda ora nyentuh asline.
                let mut katon: Vec<(String, bool)> = Vec::new();
                for scope in &self.scopes {
                    for (name, state) in scope.vars.iter() {
                        if let Some(slot) = katon.iter_mut().find(|(n, _)| n == name) {
                            *slot = (name.clone(), state.mutable);
                        } else {
                            katon.push((name.clone(), state.mutable));
                        }
                    }
                }
                katon.sort_by(|a, b| a.0.cmp(&b.0));
                self.push_scope();
                let mut result = Ok(());
                for (name, mutable) in katon {
                    result = self.declare(&name, mutable, expr.span);
                    if result.is_err() {
                        break;
                    }
                }
                for p in params {
                    if result.is_err() {
                        break;
                    }
                    result = self.declare(&p.name, false, p.span);
                }
                if result.is_ok() {
                    result = self.block(body);
                }
                self.pop_scope();
                result
            }
            ExprKind::Unary { expr, .. } => self.check_expr(expr),
            ExprKind::Binary { left, right, .. } => {
                self.check_expr(left)?;
                self.check_expr(right)
            }
            ExprKind::Ternary {
                cond,
                then_expr,
                else_expr,
            } => {
                self.check_expr(cond)?;
                self.check_expr(then_expr)?;
                self.check_expr(else_expr)
            }
            ExprKind::Logical { left, right, .. } => {
                self.check_expr(left)?;
                self.check_expr(right)
            }
            ExprKind::Call { callee, args, named } => {
                for n in named {
                    self.check_expr(&n.value)?;
                }
                self.check_call(callee, args)
            }
            ExprKind::Index { object, index } => {
                self.check_expr(index)?;
                let r = self.check_expr(object);
                if let Some(root) = self.root_of(object) {
                    if let Some((scope, _)) = self.lookup(&root) {
                        self.ensure_readable(scope, &root, object.span)?;
                    }
                }
                r
            }
            ExprKind::Slice {
                object,
                start,
                end,
                ..
            } => {
                self.check_expr(object)?;
                if let Some(s) = start {
                    self.check_expr(s)?;
                }
                if let Some(e) = end {
                    self.check_expr(e)?;
                }
                Ok(())
            }
            ExprKind::Range { start, end, .. } => {
                self.check_expr(start)?;
                self.check_expr(end)
            }
            ExprKind::Field { object, field } => {
                if let ExprKind::Ident(ns) = &object.kind {
                    if self.lookup(ns).is_none()
                        && self
                            .program
                            .resolve_qualified(self.module, ns, field)
                            .is_ok_and(|s| s.is_some())
                    {
                        return Ok(());
                    }
                }
                self.check_expr(object)?;
                if let Some(root) = self.root_of(object) {
                    if let Some((scope, _)) = self.lookup(&root) {
                        self.ensure_readable(scope, &root, object.span)?;
                    }
                }
                Ok(())
            }
            ExprKind::New { args, .. } => {
                for a in args {
                    self.check_expr(a)?;
                }
                Ok(())
            }
            ExprKind::SuperCall { args } => {
                for a in args {
                    self.check_expr(a)?;
                }
                Ok(())
            }
            ExprKind::SuperMethod { args, .. } => {
                for a in args {
                    self.check_expr(a)?;
                }
                Ok(())
            }
            ExprKind::Cast { expr, .. } => self.check_expr(expr),
            ExprKind::TypeOf(inner)
            | ExprKind::Await(inner)
            | ExprKind::Promise(inner)
            | ExprKind::Deref(inner) => self.check_expr(inner),
            ExprKind::Address(inner) => self.check_lvalue_parts(inner),
            ExprKind::Assign { op, target, value } => self.check_assign(*op, target, value),
            ExprKind::Borrow { .. } => {
                self.expr(expr)?;
                Ok(())
            }
        }
    }

    fn check_call(&mut self, callee: &Expr, args: &[Expr]) -> Result<()> {
        match &callee.kind {
            ExprKind::Ident(_) => {
                for a in args {
                    self.check_expr(a)?;
                }
                Ok(())
            }
            ExprKind::Field { object, field } => {
                if let ExprKind::Ident(ns) = &object.kind {
                    if self.lookup(ns).is_none()
                        && self
                            .program
                            .resolve_qualified(self.module, ns, field)
                            .is_ok_and(|s| s.is_some())
                    {
                        for a in args {
                            self.check_expr(a)?;
                        }
                        return Ok(());
                    }
                }
                self.check_expr(object)?;
                for a in args {
                    self.check_expr(a)?;
                }
                Ok(())
            }
            _ => {
                self.check_expr(callee)?;
                for a in args {
                    self.check_expr(a)?;
                }
                Ok(())
            }
        }
    }
}
