//! Type checker statis dengan inferensi.
//!
//! Anotasi bersifat opsional. Variabel tanpa anotasi mendapat tipe dari
//! inisialisasinya (`muwani umur = 20` diketahui compiler sebagai `angka`),
//! nilai balik fungsi tanpa anotasi diinferensikan dari `balek`, dan
//! parameter tanpa anotasi berstatus `Unknown` (gradual) sampai ada
//! pemakaian yang membuktikan sebaliknya lewat anotasi di sisi pemanggil.
//! `Unknown` adalah satu-satunya jalan keluar untuk nilai yang memang
//! dinamis di runtime; semua bentuk lain wajib konsisten secara statis.

use crate::ast::*;
use crate::error::{Diag, Result};
use crate::lang;
use crate::program::{BuiltinType, ClassKey, EnumKey, Program, ResolvedType, Symbol};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ty {
    Unknown,
    Null,
    Kosong,
    Angka,
    Desimal,
    Teks,
    Logika,
    Larik(Box<Ty>),
    Objek,
    Instance(ClassKey),
    Pilihan(EnumKey),
    Janji(Box<Ty>),
    Penunjuk,
    Pinjaman { mutable: bool, inner: Box<Ty> },
    Fungsi { params: Vec<Ty>, ret: Box<Ty> },
}

impl Ty {
    pub fn name(&self, program: &Program) -> String {
        match self {
            Ty::Unknown => "unknown".to_string(),
            Ty::Null | Ty::Kosong => "kosong".to_string(),
            Ty::Angka => "angka".to_string(),
            Ty::Desimal => "desimal".to_string(),
            Ty::Teks => "teks".to_string(),
            Ty::Logika => "logika".to_string(),
            Ty::Larik(t) => format!("larik<{}>", t.name(program)),
            Ty::Objek => "objek".to_string(),
            Ty::Instance(key) => program
                .class(*key)
                .map(|c| c.name.clone())
                .unwrap_or_else(|| "?".to_string()),
            Ty::Pilihan(key) => program
                .enumeration(*key)
                .map(|e| e.name.clone())
                .unwrap_or_else(|| "?".to_string()),
            Ty::Janji(t) => format!("janji<{}>", t.name(program)),
            Ty::Penunjuk => "penunjuk".to_string(),
            Ty::Pinjaman { mutable, inner } => {
                if *mutable {
                    format!("pinjaman muwani {}", inner.name(program))
                } else {
                    format!("pinjaman {}", inner.name(program))
                }
            }
            Ty::Fungsi { params, ret } => {
                let ps: Vec<String> = params.iter().map(|p| p.name(program)).collect();
                format!("fungsi({}) -> {}", ps.join(", "), ret.name(program))
            }
        }
    }

    fn is_unknown(&self) -> bool {
        matches!(self, Ty::Unknown)
    }

    fn is_numeric(&self) -> bool {
        matches!(self, Ty::Angka | Ty::Desimal | Ty::Unknown)
    }

    fn is_pinjaman(&self) -> bool {
        matches!(self, Ty::Pinjaman { .. })
    }
}

#[derive(Clone)]
struct Sig {
    params: Vec<Ty>,
    ret: Ty,
    ret_annotated: bool,
    is_async: bool,
    min_args: usize,
    variadic: Option<Ty>,
}

struct ParamCheck {
    name: String,
    ty: Ty,
    span: Span,
    default: Option<Expr>,
}

#[derive(Clone)]
struct FieldSig {
    ty: Ty,
    mutable: bool,
    access: Access,
}

#[derive(Clone)]
struct ClassSig {
    fields: HashMap<String, FieldSig>,
    methods: HashMap<String, Sig>,
    parent: Option<ClassKey>,
}

#[derive(Clone)]
struct VarInfo {
    ty: Ty,
    mutable: bool,
}

struct Scope {
    vars: HashMap<String, VarInfo>,
}

impl Scope {
    fn new() -> Self {
        Scope {
            vars: HashMap::new(),
        }
    }
}

pub fn check_program(program: &Program) -> Result<()> {
    let mut checker = Checker::new(program);
    checker.build_signatures()?;
    checker.check_globals()?;
    checker.check_functions(true)?;
    checker.check_functions(false)
}

struct Checker<'a> {
    program: &'a Program,
    funcs: HashMap<(usize, usize), Sig>,
    globals: HashMap<(usize, usize), Ty>,
    classes: HashMap<ClassKey, ClassSig>,
    scopes: Vec<Scope>,
    module: usize,
    self_class: Option<ClassKey>,
    in_function: bool,
    is_constructor: bool,
    ret_ty: Ty,
    ret_annotated: bool,
    return_types: Vec<Ty>,
    unsafe_depth: usize,
    loop_depth: usize,
    loop_labels: Vec<Option<String>>,
    pending_label: Option<String>,
}

impl<'a> Checker<'a> {
    fn new(program: &'a Program) -> Self {
        Checker {
            program,
            funcs: HashMap::new(),
            globals: HashMap::new(),
            classes: HashMap::new(),
            scopes: Vec::new(),
            module: 0,
            self_class: None,
            in_function: false,
            is_constructor: false,
            ret_ty: Ty::Unknown,
            ret_annotated: false,
            return_types: Vec::new(),
            unsafe_depth: 0,
            loop_depth: 0,
            loop_labels: Vec::new(),
            pending_label: None,
        }
    }

    fn err(&self, span: Span, msg: impl Into<String>) -> Diag {
        Diag::at(span, msg).with_path(self.program.module_path(self.module))
    }

    fn conv(&self, span: Span, d: Diag) -> Diag {
        d.with_span(span)
            .with_path(self.program.module_path(self.module))
    }

    fn resolve_annotation(&self, module: usize, name: &str, span: Span) -> Result<Ty> {
        let resolved = self
            .program
            .resolve_type(module, name)
            .map_err(|d| {
                d.with_span(span)
                    .with_path(self.program.module_path(module))
            })?;
        Ok(match resolved {
            ResolvedType::Builtin(b) => match b {
                BuiltinType::Angka => Ty::Angka,
                BuiltinType::Desimal => Ty::Desimal,
                BuiltinType::Teks => Ty::Teks,
                BuiltinType::Logika => Ty::Logika,
                BuiltinType::Larik => Ty::Larik(Box::new(Ty::Unknown)),
                BuiltinType::Objek => Ty::Objek,
                BuiltinType::Kosong => Ty::Kosong,
                BuiltinType::Janji => Ty::Janji(Box::new(Ty::Unknown)),
                BuiltinType::Penunjuk => Ty::Penunjuk,
                BuiltinType::Pinjaman => Ty::Pinjaman {
                    mutable: false,
                    inner: Box::new(Ty::Unknown),
                },
            },
            ResolvedType::Class(key) => Ty::Instance(key),
            ResolvedType::Enum(key) => Ty::Pilihan(key),
        })
    }

    fn sig_for_params(
        &self,
        module: usize,
        params: &[Param],
        ret_ann: &Option<String>,
        span: Span,
        default_ret: Ty,
        is_async: bool,
    ) -> Result<Sig> {
        let mut ptys = Vec::new();
        let mut min_args = 0;
        let mut variadic = None;
        for p in params {
            let ty = match &p.type_ann {
                Some(t) => self.resolve_annotation(module, t, p.span)?,
                None => Ty::Unknown,
            };
            if p.variadic {
                variadic = Some(ty.clone());
                ptys.push(Ty::Larik(Box::new(ty)));
            } else {
                if p.default.is_none() {
                    min_args += 1;
                }
                ptys.push(ty);
            }
        }
        let (ret, annotated) = match ret_ann {
            Some(t) => (self.resolve_annotation(module, t, span)?, true),
            None => (default_ret, false),
        };
        Ok(Sig {
            params: ptys,
            ret,
            ret_annotated: annotated,
            is_async,
            min_args,
            variadic,
        })
    }

    fn build_signatures(&mut self) -> Result<()> {
        for mid in 0..self.program.modules.len() {
            for (idx, item) in self.program.modules[mid].ast.items.iter().enumerate() {
                match &item.kind {
                    ItemKind::Function(f) if f.is_decl => {}
                    ItemKind::Function(f) => {
                        let sig = self.sig_for_params(
                            mid,
                            &f.params,
                            &f.ret_type,
                            f.span,
                            Ty::Unknown,
                            f.is_async,
                        )?;
                        self.funcs.insert((mid, idx), sig);
                    }
                    ItemKind::Class(c) => {
                        let key = ClassKey {
                            module: mid,
                            item: idx,
                        };
                        let parent = match &c.parent {
                            Some(p) => {
                                let ty = self.resolve_annotation(mid, p, c.span)?;
                                match ty {
                                    Ty::Instance(k) => Some(k),
                                    _ => None,
                                }
                            }
                            None => None,
                        };
                        let mut fields = HashMap::new();
                        for field in &c.fields {
                            let ty = match &field.type_ann {
                                Some(t) => self.resolve_annotation(mid, t, field.span)?,
                                None => Ty::Unknown,
                            };
                            fields.insert(
                                field.name.clone(),
                                FieldSig {
                                    ty,
                                    mutable: field.mutable,
                                    access: field.access,
                                },
                            );
                        }
                        let mut methods = HashMap::new();
                        for method in &c.methods {
                            let default_ret = if method.name == "anyar" {
                                Ty::Instance(key)
                            } else {
                                Ty::Unknown
                            };
                            let sig = self.sig_for_params(
                                mid,
                                &method.params,
                                &method.ret_type,
                                method.span,
                                default_ret,
                                false,
                            )?;
                            methods.insert(method.name.clone(), sig);
                        }
                        self.classes.insert(
                            key,
                            ClassSig {
                                fields,
                                methods,
                                parent,
                            },
                        );
                    }
                    ItemKind::Stmt(stmt)
                        if matches!(stmt.kind, StmtKind::VarDecl { .. }) =>
                    {
                        let type_ann = match &stmt.kind {
                            StmtKind::VarDecl { type_ann, .. } => type_ann.clone(),
                            _ => None,
                        };
                        let ty = match type_ann {
                            Some(t) => self.resolve_annotation(mid, &t, stmt.span)?,
                            None => Ty::Unknown,
                        };
                        self.globals.insert((mid, idx), ty);
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    fn check_globals(&mut self) -> Result<()> {
        let order = self.program.order.clone();
        for &mid in &order {
            self.module = mid;
            self.self_class = None;
            self.in_function = false;
            self.is_constructor = false;
            self.ret_ty = Ty::Unknown;
            self.ret_annotated = false;
            self.return_types.clear();
            self.unsafe_depth = 0;
            self.loop_depth = 0;
            self.loop_labels.clear();
            self.pending_label = None;
            self.scopes = vec![Scope::new()];
            let items = self.program.modules[mid].ast.items.clone();
            for (idx, item) in items.iter().enumerate() {
                if let ItemKind::Stmt(stmt) = &item.kind {
                    if let StmtKind::VarDecl {
                        name,
                        type_ann,
                        init,
                        ..
                    } = &stmt.kind
                    {
                        let annotated = type_ann.is_some();
                        let init_ty = match init {
                            Some(e) => {
                                let ty = self.check_expr(e)?;
                                if ty.is_pinjaman()
                                    && !matches!(e.kind, ExprKind::Borrow { .. })
                                {
                                    return Err(self.err(
                                        e.span,
                                        format!(
                                            "referensi '{}' mung kena diinisialisasi saka 'pinjam'",
                                            name
                                        ),
                                    ));
                                }
                                Some(ty)
                            }
                            None => None,
                        };
                        let declared = self.globals.get(&(mid, idx)).cloned().unwrap_or(Ty::Unknown);
                        if let Some(it) = &init_ty {
                            self.check_assignable(it, &declared, stmt.span, &format!("variabel '{}'", name))?;
                        }
                        if !annotated {
                            if let Some(it) = init_ty {
                                self.globals.insert((mid, idx), it);
                            }
                        }
                    } else {
                        self.check_stmt(stmt)?;
                    }
                }
            }
            self.scopes.clear();
        }
        Ok(())
    }

    fn check_functions(&mut self, collect: bool) -> Result<()> {
        // Fungsi tingkat atas.
        let mut top: Vec<(usize, usize)> = Vec::new();
        for mid in 0..self.program.modules.len() {
            for (idx, item) in self.program.modules[mid].ast.items.iter().enumerate() {
                if matches!(&item.kind, ItemKind::Function(f) if !f.is_decl) {
                    top.push((mid, idx));
                }
            }
        }
        for (mid, idx) in top {
            let func = match &self.program.modules[mid].ast.items[idx].kind {
                ItemKind::Function(f) => f.clone(),
                _ => continue,
            };
            let sig = self
                .funcs
                .get(&(mid, idx))
                .cloned()
                .ok_or_else(|| Diag::new("tanda tangan fungsi ora ditemokake"))?;
            let params: Vec<ParamCheck> = func
                .params
                .iter()
                .zip(sig.params.iter())
                .map(|(p, t)| ParamCheck {
                    name: p.name.clone(),
                    ty: t.clone(),
                    span: p.span,
                    default: p.default.clone(),
                })
                .collect();
            let inferred = self.check_body(
                mid,
                None,
                &params,
                &func.body,
                sig.ret.clone(),
                sig.ret_annotated,
                false,
            )?;
            if collect && !sig.ret_annotated {
                if let Some(s) = self.funcs.get_mut(&(mid, idx)) {
                    if s.ret.is_unknown() {
                        s.ret = inferred;
                    }
                }
            }
        }

        // Metode kelas.
        let class_items: Vec<(ClassKey, usize)> = {
            let mut v = Vec::new();
            for mid in 0..self.program.modules.len() {
                for (idx, item) in self.program.modules[mid].ast.items.iter().enumerate() {
                    if let ItemKind::Class(c) = &item.kind {
                        for (mi, _) in c.methods.iter().enumerate() {
                            v.push((ClassKey { module: mid, item: idx }, mi));
                        }
                    }
                }
            }
            v
        };
        for (key, mi) in class_items {
            let class = self
                .program
                .class(key)
                .ok_or_else(|| Diag::new("kelas ora ditemokake"))?
                .clone();
            let method = class.methods[mi].clone();
            let sig = self
                .classes
                .get(&key)
                .and_then(|c| c.methods.get(&method.name))
                .cloned()
                .ok_or_else(|| Diag::new("tanda tangan metode ora ditemokake"))?;
            let params: Vec<ParamCheck> = method
                .params
                .iter()
                .zip(sig.params.iter())
                .map(|(p, t)| ParamCheck {
                    name: p.name.clone(),
                    ty: t.clone(),
                    span: p.span,
                    default: p.default.clone(),
                })
                .collect();
            let is_ctor = method.name == "anyar";
            let inferred = self.check_body(
                key.module,
                Some(key),
                &params,
                &method.body,
                sig.ret.clone(),
                sig.ret_annotated,
                is_ctor,
            )?;
            if collect && !sig.ret_annotated && !is_ctor {
                if let Some(c) = self.classes.get_mut(&key) {
                    if let Some(s) = c.methods.get_mut(&method.name) {
                        if s.ret.is_unknown() {
                            s.ret = inferred;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn check_body(
        &mut self,
        module: usize,
        self_class: Option<ClassKey>,
        params: &[ParamCheck],
        body: &[Stmt],
        ret_ty: Ty,
        ret_annotated: bool,
        is_constructor: bool,
    ) -> Result<Ty> {
        let old_module = self.module;
        let old_self = std::mem::replace(&mut self.self_class, self_class);
        let old_in_fn = self.in_function;
        self.in_function = true;
        let old_ctor = self.is_constructor;
        self.is_constructor = is_constructor;
        let old_ret = std::mem::replace(&mut self.ret_ty, ret_ty.clone());
        let old_ann = self.ret_annotated;
        self.ret_annotated = ret_annotated;
        let old_returns = std::mem::take(&mut self.return_types);
        let old_unsafe = self.unsafe_depth;
        self.unsafe_depth = 0;
        let old_loop = self.loop_depth;
        self.loop_depth = 0;
        let old_labels = std::mem::take(&mut self.loop_labels);
        let old_pending = self.pending_label.take();
        self.module = module;

        let old_scopes = std::mem::replace(&mut self.scopes, vec![Scope::new()]);
        for p in params {
            if let Some(default) = &p.default {
                let ty = self.check_expr(default)?;
                self.check_assignable(
                    &ty,
                    &p.ty,
                    default.span,
                    &format!("nilai wiwitan parameter '{}'", p.name),
                )?;
            }
            self.declare(&p.name, p.ty.clone(), false, p.span)?;
        }
        let mut result: Result<()> = Ok(());
        for stmt in body {
            if let Err(d) = self.check_stmt(stmt) {
                result = Err(d);
                break;
            }
        }
        let returns = std::mem::take(&mut self.return_types);
        let inferred = if returns.is_empty() {
            Ty::Kosong
        } else {
            returns.into_iter().fold(Ty::Unknown, |acc, t| join(&acc, &t))
        };

        if result.is_ok()
            && ret_annotated
            && !is_constructor
            && !matches!(ret_ty, Ty::Kosong | Ty::Unknown)
            && !stmts_return(body)
        {
            result = Err(self.err(
                Span::new(1, 1),
                format!(
                    "fungsi kudu mbalekake {}",
                    ret_ty.name(self.program)
                ),
            ));
        }

        self.scopes = old_scopes;
        self.module = old_module;
        self.self_class = old_self;
        self.in_function = old_in_fn;
        self.is_constructor = old_ctor;
        self.ret_ty = old_ret;
        self.ret_annotated = old_ann;
        self.return_types = old_returns;
        self.unsafe_depth = old_unsafe;
        self.loop_depth = old_loop;
        self.loop_labels = old_labels;
        self.pending_label = old_pending;
        result?;
        Ok(inferred)
    }

    fn push_scope(&mut self) {
        self.scopes.push(Scope::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn declare(&mut self, name: &str, ty: Ty, mutable: bool, span: Span) -> Result<()> {
        let no_scope = self.err(span, "scope ora ana");
        let scope = self.scopes.last_mut().ok_or(no_scope)?;
        if scope.vars.contains_key(name) {
            return Err(self.err(span, format!("variabel '{}' dobel ing scope iki", name)));
        }
        scope.vars.insert(name.to_string(), VarInfo { ty, mutable });
        Ok(())
    }

    fn lookup_local(&self, name: &str) -> Option<VarInfo> {
        for scope in self.scopes.iter().rev() {
            if let Some(v) = scope.vars.get(name) {
                return Some(v.clone());
            }
        }
        None
    }

    fn refine_local(&mut self, name: &str, ty: Ty) {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(v) = scope.vars.get_mut(name) {
                if v.ty.is_unknown() {
                    v.ty = ty;
                }
                return;
            }
        }
    }

    fn global_info(&self, sym: Symbol) -> Option<(Ty, bool)> {
        let (m, i) = (sym.module(), sym.item());
        let ty = self.globals.get(&(m, i)).cloned()?;
        let mutable = match self.program.global(sym) {
            Some((_, mutable, ..)) => mutable,
            None => false,
        };
        Some((ty, mutable))
    }

    fn symbol_for(&self, name: &str, span: Span) -> Result<Option<Symbol>> {
        self.program
            .lookup_symbol(self.module, name)
            .map_err(|d| self.conv(span, d))
    }

    fn compatible(&self, from: &Ty, to: &Ty) -> bool {
        if from.is_unknown() || to.is_unknown() {
            return true;
        }
        if from == to {
            return true;
        }
        match (from, to) {
            (Ty::Null, Ty::Kosong) => true,
            (Ty::Larik(a), Ty::Larik(b)) => self.compatible(a, b) || self.compatible(b, a),
            (Ty::Janji(a), Ty::Janji(b)) => self.compatible(a, b) || self.compatible(b, a),
            (Ty::Instance(child), Ty::Instance(parent)) => {
                self.program.is_subclass(*child, *parent).unwrap_or(false)
            }
            (
                Ty::Fungsi {
                    params: from_params,
                    ret: from_ret,
                },
                Ty::Fungsi {
                    params: to_params,
                    ret: to_ret,
                },
            ) => {
                from_params.len() == to_params.len()
                    && from_params.iter().zip(to_params).all(|(a, b)| {
                        self.compatible(a, b) && self.compatible(b, a)
                    })
                    && self.compatible(from_ret, to_ret)
            }
            (
                Ty::Pinjaman {
                    mutable: from_mut,
                    inner: from_inner,
                },
                Ty::Pinjaman {
                    mutable: to_mut,
                    inner: to_inner,
                },
            ) => {
                (*from_mut || !*to_mut)
                    && (self.compatible(from_inner, to_inner)
                        || self.compatible(to_inner, from_inner))
            }
            _ => false,
        }
    }

    fn check_assignable(
        &self,
        from: &Ty,
        to: &Ty,
        span: Span,
        what: &str,
    ) -> Result<()> {
        if self.compatible(from, to) {
            Ok(())
        } else {
            Err(self.err(
                span,
                format!(
                    "{} kudu {}, dudu {}",
                    what,
                    to.name(self.program),
                    from.name(self.program)
                ),
            ))
        }
    }

    fn check_arity(&self, name: &str, got: usize, want: usize, span: Span) -> Result<()> {
        if got == want {
            Ok(())
        } else {
            Err(self.err(
                span,
                format!("'{}' butuh {} argumen, diwenehi {}", name, want, got),
            ))
        }
    }

    fn require_text(&self, ty: &Ty, span: Span, what: &str) -> Result<()> {
        if matches!(ty, Ty::Teks | Ty::Unknown) {
            Ok(())
        } else {
            Err(self.err(
                span,
                format!("{} butuh teks, dudu {}", what, ty.name(self.program)),
            ))
        }
    }

    fn require_numeric(&self, ty: &Ty, span: Span, what: &str) -> Result<()> {
        if ty.is_numeric() {
            Ok(())
        } else {
            Err(self.err(
                span,
                format!("{} butuh angka, dudu {}", what, ty.name(self.program)),
            ))
        }
    }

    fn class_chain(&self, mut key: ClassKey) -> Vec<ClassKey> {
        let mut out = Vec::new();
        let mut guard = std::collections::HashSet::new();
        loop {
            if !guard.insert(key) {
                break;
            }
            out.push(key);
            let parent = self.classes.get(&key).and_then(|c| c.parent);
            match parent {
                Some(p) => key = p,
                None => break,
            }
        }
        out
    }

    fn find_field(&self, key: ClassKey, name: &str) -> Option<(Ty, bool, Access)> {
        for k in self.class_chain(key) {
            if let Some(f) = self.classes.get(&k).and_then(|c| c.fields.get(name)) {
                return Some((f.ty.clone(), f.mutable, f.access));
            }
        }
        None
    }

    fn find_method(&self, key: ClassKey, name: &str) -> Option<Sig> {
        for k in self.class_chain(key) {
            if let Some(m) = self.classes.get(&k).and_then(|c| c.methods.get(name)) {
                return Some(m.clone());
            }
        }
        None
    }

    fn check_call_args(
        &self,
        label: &str,
        sig: &Sig,
        args: &[Expr],
        arg_tys: &[Ty],
        span: Span,
    ) -> Result<Ty> {
        let fixed = sig.params.len() - usize::from(sig.variadic.is_some());
        if args.len() < sig.min_args {
            return Err(self.err(
                span,
                format!(
                    "'{}' butuh paling sethithik {} argumen, diwenehi {}",
                    label,
                    sig.min_args,
                    args.len()
                ),
            ));
        }
        if sig.variadic.is_none() && args.len() > fixed {
            return Err(self.err(
                span,
                format!(
                    "'{}' butuh paling akeh {} argumen, diwenehi {}",
                    label,
                    fixed,
                    args.len()
                ),
            ));
        }
        for (i, (arg, ty)) in args.iter().zip(arg_tys.iter()).enumerate() {
            let want = if i < fixed {
                &sig.params[i]
            } else {
                sig.variadic.as_ref().expect("variadic")
            };
            if ty.is_pinjaman() && !want.is_pinjaman() && !matches!(&arg.kind, ExprKind::Borrow { .. }) {
                return Err(self.err(
                    arg.span,
                    "referensi ora kena disimpen; gunakake langsung nganggo pinjam",
                ));
            }
            if ty.is_pinjaman() && !self.compatible(ty, want) {
                return Err(self.err(
                    arg.span,
                    format!(
                        "argumen {} '{}' kudu {}, dudu {}",
                        i + 1,
                        label,
                        want.name(self.program),
                        ty.name(self.program)
                    ),
                ));
            }
            self.check_assignable(
                ty,
                want,
                arg.span,
                &format!("argumen {} '{}'", i + 1, label),
            )?;
        }
        if sig.is_async {
            Ok(Ty::Janji(Box::new(sig.ret.clone())))
        } else {
            Ok(sig.ret.clone())
        }
    }

    fn check_stmts(&mut self, stmts: &[Stmt]) -> Result<()> {
        for stmt in stmts {
            self.check_stmt(stmt)?;
        }
        Ok(())
    }

    fn check_block(&mut self, stmts: &[Stmt]) -> Result<()> {
        self.push_scope();
        let r = self.check_stmts(stmts);
        self.pop_scope();
        r
    }

    fn check_stmt(&mut self, stmt: &Stmt) -> Result<()> {
        match &stmt.kind {
            StmtKind::VarDecl {
                mutable,
                name,
                type_ann,
                init,
            } => {
                let annotated = match type_ann {
                    Some(t) => Some(self.resolve_annotation(self.module, t, stmt.span)?),
                    None => None,
                };
                let init_ty = match init {
                    Some(e) => {
                        let ty = self.check_expr(e)?;
                        if ty.is_pinjaman()
                            && !matches!(e.kind, ExprKind::Borrow { .. })
                        {
                            return Err(self.err(
                                e.span,
                                format!(
                                    "referensi '{}' mung kena diinisialisasi saka 'pinjam'",
                                    name
                                ),
                            ));
                        }
                        if annotated.is_none()
                            && matches!(ty, Ty::Penunjuk)
                            && self.unsafe_depth == 0
                        {
                            return Err(self.err(
                                e.span,
                                "penunjuk mentah mung kena ing blok baku",
                            ));
                        }
                        Some(ty)
                    }
                    None => None,
                };
                let declared = match (&annotated, &init_ty) {
                    (Some(t), _) => t.clone(),
                    (None, Some(t)) => t.clone(),
                    (None, None) => Ty::Unknown,
                };
                if let (Some(want), Some(got)) = (&annotated, &init_ty) {
                    self.check_assignable(
                        got,
                        want,
                        stmt.span,
                        &format!("variabel '{}'", name),
                    )?;
                }
                if !mutable && init.is_none() && annotated.is_none() {
                    // saklek tanpa nilai dan tanpa anotasi tetap diperbolehkan
                    // oleh parser hanya bila ada inisialisasi; di sini aman.
                }
                self.declare(name, declared, *mutable, stmt.span)
            }
            StmtKind::Destructure {
                mutable,
                init,
                targets,
            } => {
                let it = self.check_expr(init)?;
                let is_obj = targets.iter().any(|(k, _)| k.is_some());
                if is_obj {
                    if !matches!(it, Ty::Objek | Ty::Instance(_) | Ty::Unknown) {
                        return Err(self.err(
                            init.span,
                            format!(
                                "destrukturisasi objek butuh objek, dudu {}",
                                it.name(self.program)
                            ),
                        ));
                    }
                } else if !matches!(it, Ty::Larik(_) | Ty::Teks | Ty::Unknown) {
                    return Err(self.err(
                        init.span,
                        format!(
                            "destrukturisasi larik butuh larik utawa teks, dudu {}",
                            it.name(self.program)
                        ),
                    ));
                }
                for (key, name) in targets {
                    let ty = if is_obj {
                        match (&it, key) {
                            (Ty::Instance(k), Some(field)) => self
                                .find_field(*k, field)
                                .map(|(ty, _, _)| ty)
                                .unwrap_or(Ty::Unknown),
                            _ => Ty::Unknown,
                        }
                    } else {
                        match &it {
                            Ty::Larik(t) => (**t).clone(),
                            Ty::Teks => Ty::Teks,
                            _ => Ty::Unknown,
                        }
                    };
                    self.declare(name, ty, *mutable, stmt.span)?;
                }
                Ok(())
            }
            StmtKind::Block(body) => self.check_block(body),
            StmtKind::Baku(body) => {
                self.unsafe_depth += 1;
                let r = self.check_block(body);
                self.unsafe_depth -= 1;
                r
            }
            StmtKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                let ct = self.check_expr(cond)?;
                if !matches!(ct, Ty::Logika | Ty::Unknown) {
                    return Err(self.err(
                        cond.span,
                        format!("syarat nek kudu logika, dudu {}", ct.name(self.program)),
                    ));
                }
                self.check_block(then_branch)?;
                if let Some(else_branch) = else_branch {
                    self.check_stmt(else_branch)?;
                }
                Ok(())
            }
            StmtKind::While { cond, body } => {
                let ct = self.check_expr(cond)?;
                if !matches!(ct, Ty::Logika | Ty::Unknown) {
                    return Err(self.err(
                        cond.span,
                        format!("syarat muter kudu logika, dudu {}", ct.name(self.program)),
                    ));
                }
                let label = self.pending_label.take();
                self.loop_labels.push(label);
                self.loop_depth += 1;
                let r = self.check_block(body);
                self.loop_depth -= 1;
                self.loop_labels.pop();
                r
            }
            StmtKind::DoUntil { cond, body } => {
                let label = self.pending_label.take();
                self.loop_labels.push(label);
                self.loop_depth += 1;
                self.check_block(body)?;
                self.loop_depth -= 1;
                self.loop_labels.pop();
                let ct = self.check_expr(cond)?;
                if !matches!(ct, Ty::Logika | Ty::Unknown) {
                    return Err(self.err(
                        cond.span,
                        format!("syarat nganti kudu logika, dudu {}", ct.name(self.program)),
                    ));
                }
                Ok(())
            }
            StmtKind::ForEach {
                key,
                value,
                iterable,
                body,
            } => {
                let it = self.check_expr(iterable)?;
                let (key_ty, value_ty) = match &it {
                    Ty::Larik(t) => (Ty::Angka, (**t).clone()),
                    Ty::Teks => (Ty::Angka, Ty::Teks),
                    Ty::Objek => (Ty::Teks, Ty::Unknown),
                    Ty::Unknown => (Ty::Unknown, Ty::Unknown),
                    other => {
                        return Err(self.err(
                            iterable.span,
                            format!("coli butuh larik, teks, utawa objek, dudu {}", other.name(self.program)),
                        ));
                    }
                };
                self.push_scope();
                let mut result = Ok(());
                if let Some(k) = key {
                    result = self.declare(k, key_ty, false, stmt.span);
                }
                if result.is_ok() {
                    result = self.declare(value, value_ty, false, stmt.span);
                }
                if result.is_ok() {
                    let label = self.pending_label.take();
                    self.loop_labels.push(label);
                    self.loop_depth += 1;
                    result = self.check_stmts(body);
                    self.loop_depth -= 1;
                    self.loop_labels.pop();
                }
                self.pop_scope();
                result
            }
            StmtKind::Break => {
                if self.loop_depth == 0 {
                    Err(self.err(stmt.span, "'mandek' mung kena ing njero puteran"))
                } else {
                    Ok(())
                }
            }
            StmtKind::Continue => {
                if self.loop_depth == 0 {
                    Err(self.err(stmt.span, "'skip' mung kena ing njero puteran"))
                } else {
                    Ok(())
                }
            }
            StmtKind::BreakLabel(label) => {
                if !self.loop_labels.iter().any(|l| l.as_deref() == Some(label)) {
                    Err(self.err(
                        stmt.span,
                        format!("ora ana puteran kanthi label '{}'", label),
                    ))
                } else {
                    Ok(())
                }
            }
            StmtKind::ContinueLabel(label) => {
                if !self.loop_labels.iter().any(|l| l.as_deref() == Some(label)) {
                    Err(self.err(
                        stmt.span,
                        format!("ora ana puteran kanthi label '{}'", label),
                    ))
                } else {
                    Ok(())
                }
            }
            StmtKind::Labeled { label, body } => {
                if !matches!(
                    body.kind,
                    StmtKind::While { .. } | StmtKind::ForEach { .. } | StmtKind::DoUntil { .. }
                ) {
                    return Err(self.err(
                        stmt.span,
                        "label mung kena ing puteran muter, coli, utawa nganti",
                    ));
                }
                if self.loop_labels.iter().any(|l| l.as_deref() == Some(label)) {
                    return Err(self.err(
                        stmt.span,
                        format!("label puteran '{}' dobel", label),
                    ));
                }
                let old = self.pending_label.replace(label.clone());
                let r = self.check_stmt(body);
                self.pending_label = old;
                r
            }
            StmtKind::Return(expr) => {
                if !self.in_function {
                    return Err(self.err(stmt.span, "'balek' mung kena ing njero fungsi"));
                }
                let ty = match expr {
                    Some(e) => {
                        let t = self.check_expr(e)?;
                        if t.is_pinjaman() {
                            return Err(self.err(
                                e.span,
                                "referensi ora kena dibalekake saka fungsi",
                            ));
                        }
                        t
                    }
                    None => Ty::Kosong,
                };
                if self.is_constructor {
                    return Ok(());
                }
                if self.ret_annotated {
                    self.check_assignable(&ty, &self.ret_ty.clone(), stmt.span, "nilai bali")?;
                } else {
                    self.return_types.push(ty);
                }
                Ok(())
            }
            StmtKind::Try {
                body,
                catch,
                finally,
            } => {
                self.check_block(body)?;
                if let Some(c) = catch {
                    self.push_scope();
                    let mut result = Ok(());
                    if let Some(binding) = &c.binding {
                        result = self.declare(binding, Ty::Unknown, false, stmt.span);
                    }
                    if result.is_ok() {
                        result = self.check_stmts(&c.body);
                    }
                    self.pop_scope();
                    result?;
                }
                if let Some(f) = finally {
                    self.check_block(f)?;
                }
                Ok(())
            }
            StmtKind::Throw(e) | StmtKind::Fatal(e) => {
                self.check_expr(e)?;
                Ok(())
            }
            StmtKind::Match {
                value,
                arms,
                default,
            } => {
                let vt = self.check_expr(value)?;
                for arm in arms {
                    if arm.patterns.len() > 1
                        && arm.patterns.iter().any(pattern_has_bind)
                    {
                        return Err(self.err(
                            value.span,
                            "pola ikatan mung kena siji saben cabang cocok",
                        ));
                    }
                    let mut binds = HashMap::new();
                    for pat in &arm.patterns {
                        self.check_pattern(pat, &vt, &mut binds, value.span)?;
                    }
                    self.push_scope();
                    let mut result = Ok(());
                    for (name, ty) in binds {
                        result = self.declare(&name, ty, false, value.span);
                        if result.is_err() {
                            break;
                        }
                    }
                    if result.is_ok() {
                        if let Some(guard) = &arm.guard {
                            match self.check_expr(guard) {
                                Ok(t) if matches!(t, Ty::Logika | Ty::Unknown) => {}
                                Ok(t) => {
                                    result = Err(self.err(
                                        guard.span,
                                        format!(
                                            "guard cocok kudu logika, dudu {}",
                                            t.name(self.program)
                                        ),
                                    ));
                                }
                                Err(d) => result = Err(d),
                            }
                        }
                    }
                    if result.is_ok() {
                        result = self.check_stmts(&arm.body);
                    }
                    self.pop_scope();
                    result?;
                }
                self.check_match_exhaustive(&vt, arms, default.as_deref(), value.span)?;
                if let Some(d) = default {
                    self.check_block(d)?;
                }
                Ok(())
            }
            StmtKind::Gas(e) => {
                self.check_expr(e)?;
                Ok(())
            }
            StmtKind::Exit(expr) => {
                if let Some(e) = expr {
                    let t = self.check_expr(e)?;
                    if !matches!(t, Ty::Angka | Ty::Logika | Ty::Unknown) {
                        return Err(self.err(
                            e.span,
                            format!("wis butuh angka, dudu {}", t.name(self.program)),
                        ));
                    }
                }
                Ok(())
            }
            StmtKind::Expr(e) => {
                self.check_expr(e)?;
                Ok(())
            }
        }
    }

    fn pattern_compatible(&self, value: &Ty, pat: &Ty) -> bool {
        if value.is_unknown() || pat.is_unknown() {
            return true;
        }
        if value.is_numeric() && pat.is_numeric() {
            return !matches!(value, Ty::Unknown) || !matches!(pat, Ty::Unknown);
        }
        self.compatible(pat, value) || self.compatible(value, pat)
    }

    fn check_match_exhaustive(
        &self,
        value: &Ty,
        arms: &[MatchArm],
        default: Option<&[Stmt]>,
        span: Span,
    ) -> Result<()> {
        if default.is_some() {
            return Ok(());
        }
        let catch_all = arms.iter().any(|arm| {
            arm.guard.is_none()
                && arm
                    .patterns
                    .iter()
                    .any(|p| matches!(p, Pattern::Wildcard | Pattern::Bind(_)))
        });
        if catch_all {
            return Ok(());
        }
        match value {
            Ty::Pilihan(key) => {
                let decl = self
                    .program
                    .enumeration(*key)
                    .ok_or_else(|| self.err(span, "pilihan ora ditemokake"))?;
                let mut covered = std::collections::HashSet::new();
                for arm in arms {
                    if arm.guard.is_some() {
                        continue;
                    }
                    for pat in &arm.patterns {
                        if let Pattern::Enum { enum_name, variant } = pat {
                            if *enum_name == decl.name {
                                covered.insert(variant.clone());
                            }
                        }
                    }
                }
                let missing: Vec<String> = decl
                    .variants
                    .iter()
                    .filter(|v| !covered.contains(&v.name))
                    .map(|v| v.name.clone())
                    .collect();
                if missing.is_empty() {
                    Ok(())
                } else {
                    Err(self.err(
                        span,
                        format!(
                            "cocok ora lengkap; varian durung ditangani: {}",
                            missing.join(", ")
                        ),
                    ))
                }
            }
            Ty::Logika => {
                let mut covered = std::collections::HashSet::new();
                for arm in arms {
                    if arm.guard.is_some() {
                        continue;
                    }
                    for pat in &arm.patterns {
                        if let Pattern::Bool(b) = pat {
                            covered.insert(*b);
                        }
                    }
                }
                let missing: Vec<&str> = [true, false]
                    .into_iter()
                    .filter(|b| !covered.contains(b))
                    .map(|b| if b { "iyo" } else { "ora" })
                    .collect();
                if missing.is_empty() {
                    Ok(())
                } else {
                    Err(self.err(
                        span,
                        format!(
                            "cocok ora lengkap; nilai durung ditangani: {}",
                            missing.join(", ")
                        ),
                    ))
                }
            }
            _ => Ok(()),
        }
    }

    fn check_pattern(
        &mut self,
        pat: &Pattern,
        value: &Ty,
        binds: &mut HashMap<String, Ty>,
        span: Span,
    ) -> Result<()> {
        match pat {
            Pattern::Wildcard => Ok(()),
            Pattern::Bind(name) => {
                if binds.contains_key(name) {
                    return Err(self.err(
                        span,
                        format!("ikatan pola '{}' dobel ing cabang iki", name),
                    ));
                }
                binds.insert(name.clone(), value.clone());
                Ok(())
            }
            Pattern::Array(items) => match value {
                Ty::Larik(t) => {
                    for item in items {
                        self.check_pattern(item, t, binds, span)?;
                    }
                    Ok(())
                }
                Ty::Unknown => {
                    for item in items {
                        self.check_pattern(item, &Ty::Unknown, binds, span)?;
                    }
                    Ok(())
                }
                other => Err(self.err(
                    span,
                    format!(
                        "pola larik ora cocok karo {}",
                        other.name(self.program)
                    ),
                )),
            },
            Pattern::Object(entries) => match value {
                Ty::Objek => {
                    for (_, item) in entries {
                        self.check_pattern(item, &Ty::Unknown, binds, span)?;
                    }
                    Ok(())
                }
                Ty::Instance(key) => {
                    for (name, item) in entries {
                        let (ty, _, _) = self.find_field(*key, name).ok_or_else(|| {
                            self.err(
                                span,
                                format!("golongan iki ora duwe field '{}'", name),
                            )
                        })?;
                        self.check_pattern(item, &ty, binds, span)?;
                    }
                    Ok(())
                }
                Ty::Unknown => {
                    for (_, item) in entries {
                        self.check_pattern(item, &Ty::Unknown, binds, span)?;
                    }
                    Ok(())
                }
                other => Err(self.err(
                    span,
                    format!(
                        "pola objek ora cocok karo {}",
                        other.name(self.program)
                    ),
                )),
            },
            Pattern::Enum { enum_name, variant } => {
                let sym = self.symbol_for(enum_name, span)?;
                let Some(Symbol::Enum { module, item }) = sym else {
                    return Err(self.err(
                        span,
                        format!("'{}' dudu pilihan", enum_name),
                    ));
                };
                let key = EnumKey { module, item };
                let decl = self
                    .program
                    .enumeration(key)
                    .ok_or_else(|| self.err(span, "pilihan ora ditemokake"))?;
                if !decl.variants.iter().any(|v| v.name == *variant) {
                    return Err(self.err(
                        span,
                        format!("pilihan '{}' ora duwe varian '{}'", enum_name, variant),
                    ));
                }
                match value {
                    Ty::Pilihan(vkey) if *vkey == key => Ok(()),
                    Ty::Unknown => Ok(()),
                    other => Err(self.err(
                        span,
                        format!(
                            "pola {}.{} ora cocok karo {}",
                            enum_name,
                            variant,
                            other.name(self.program)
                        ),
                    )),
                }
            }
            _ => {
                let pt = pattern_ty(pat);
                if self.pattern_compatible(value, &pt) {
                    Ok(())
                } else {
                    Err(self.err(
                        span,
                        format!(
                            "pola {} ora cocok karo {}",
                            pt.name(self.program),
                            value.name(self.program)
                        ),
                    ))
                }
            }
        }
    }

    fn root_var(&self, expr: &Expr) -> Option<String> {
        match &expr.kind {
            ExprKind::Ident(name) => Some(name.clone()),
            ExprKind::Field { object, .. } => self.root_var(object),
            ExprKind::Index { object, .. } => self.root_var(object),
            _ => None,
        }
    }

    fn var_info_for_name(&self, name: &str) -> Option<VarInfo> {
        if let Some(local) = self.lookup_local(name) {
            return Some(local);
        }
        let sym = self.program.lookup_symbol(self.module, name).ok().flatten()?;
        if let Some((ty, mutable)) = self.global_info(sym) {
            return Some(VarInfo { ty, mutable });
        }
        None
    }

    fn iter_pair_ty(&mut self, iterable: &Expr) -> Result<(Ty, Ty)> {
        let it = self.check_expr(iterable)?;
        match &it {
            Ty::Larik(t) => Ok((Ty::Angka, (**t).clone())),
            Ty::Teks => Ok((Ty::Angka, Ty::Teks)),
            Ty::Objek => Ok((Ty::Teks, Ty::Unknown)),
            Ty::Unknown => Ok((Ty::Unknown, Ty::Unknown)),
            other => Err(self.err(
                iterable.span,
                format!(
                    "coli butuh larik, teks, utawa objek, dudu {}",
                    other.name(self.program)
                ),
            )),
        }
    }

    fn check_expr(&mut self, expr: &Expr) -> Result<Ty> {
        match &expr.kind {
            ExprKind::Null => Ok(Ty::Null),
            ExprKind::Bool(_) => Ok(Ty::Logika),
            ExprKind::Int(_) => Ok(Ty::Angka),
            ExprKind::Float(_) => Ok(Ty::Desimal),
            ExprKind::Text(_) => Ok(Ty::Teks),
            ExprKind::Ident(name) => self.ident_ty(name, expr.span),
            ExprKind::This => match self.self_class {
                Some(key) => Ok(Ty::Instance(key)),
                None => Err(self.err(expr.span, "'iki' mung kena ing njero metode")),
            },
            ExprKind::Array(items) => {
                let mut acc = Ty::Unknown;
                let mut first = true;
                for item in items {
                    let t = self.check_expr(item)?;
                    if t.is_pinjaman() {
                        return Err(self.err(item.span, "referensi ora kena disimpen ing larik"));
                    }
                    if first {
                        acc = t;
                        first = false;
                    } else {
                        acc = join(&acc, &t);
                    }
                }
                Ok(Ty::Larik(Box::new(acc)))
            }
            ExprKind::Object(entries) => {
                for (_, value) in entries {
                    let t = self.check_expr(value)?;
                    if t.is_pinjaman() {
                        return Err(self.err(value.span, "referensi ora kena disimpen ing objek"));
                    }
                }
                Ok(Ty::Objek)
            }
            ExprKind::ListComp {
                element,
                key,
                value,
                iterable,
                guard,
            } => {
                let (key_ty, value_ty) = self.iter_pair_ty(iterable)?;
                self.push_scope();
                let mut result = Ok(());
                if let Some(k) = key {
                    result = self.declare(k, key_ty, false, expr.span);
                }
                if result.is_ok() {
                    result = self.declare(value, value_ty, false, expr.span);
                }
                if result.is_ok() {
                    if let Some(g) = guard {
                        match self.check_expr(g) {
                            Ok(t) if matches!(t, Ty::Logika | Ty::Unknown) => {}
                            Ok(t) => {
                                result = Err(self.err(
                                    g.span,
                                    format!("guard komprehensi kudu logika, dudu {}", t.name(self.program)),
                                ))
                            }
                            Err(e) => result = Err(e),
                        }
                    }
                }
                let mut elem_ty = Ty::Unknown;
                if result.is_ok() {
                    match self.check_expr(element) {
                        Ok(t) => elem_ty = t,
                        Err(e) => result = Err(e),
                    }
                }
                self.pop_scope();
                result?;
                Ok(Ty::Larik(Box::new(elem_ty)))
            }
            ExprKind::ObjectComp {
                key,
                value,
                key_var,
                value_var,
                iterable,
                guard,
            } => {
                let (key_ty, value_ty) = self.iter_pair_ty(iterable)?;
                self.push_scope();
                let mut result = self.declare(key_var, key_ty, false, expr.span);
                if result.is_ok() {
                    result = self.declare(value_var, value_ty, false, expr.span);
                }
                if result.is_ok() {
                    if let Some(g) = guard {
                        match self.check_expr(g) {
                            Ok(t) if matches!(t, Ty::Logika | Ty::Unknown) => {}
                            Ok(t) => {
                                result = Err(self.err(
                                    g.span,
                                    format!("guard komprehensi kudu logika, dudu {}", t.name(self.program)),
                                ))
                            }
                            Err(e) => result = Err(e),
                        }
                    }
                }
                if result.is_ok() {
                    match self.check_expr(key) {
                        Ok(Ty::Teks) | Ok(Ty::Unknown) => {}
                        Ok(t) => {
                            result = Err(self.err(
                                key.span,
                                format!("kunci komprehensi kudu teks, dudu {}", t.name(self.program)),
                            ))
                        }
                        Err(e) => result = Err(e),
                    }
                }
                if result.is_ok() {
                    if let Err(e) = self.check_expr(value) {
                        result = Err(e);
                    }
                }
                self.pop_scope();
                result?;
                Ok(Ty::Objek)
            }
            ExprKind::Unary { op, expr } => {
                let t = self.check_expr(expr)?;
                match op {
                    UnOp::Neg | UnOp::Pos => {
                        if !t.is_numeric() {
                            return Err(self.err(
                                expr.span,
                                format!("tanda +/- butuh angka, dudu {}", t.name(self.program)),
                            ));
                        }
                        Ok(t)
                    }
                    UnOp::Not => {
                        if !matches!(t, Ty::Logika | Ty::Unknown) {
                            return Err(self.err(
                                expr.span,
                                format!("! butuh logika, dudu {}", t.name(self.program)),
                            ));
                        }
                        Ok(Ty::Logika)
                    }
                    UnOp::BitNot => {
                        if !matches!(t, Ty::Angka | Ty::Unknown) {
                            return Err(self.err(
                                expr.span,
                                format!("~ butuh angka, dudu {}", t.name(self.program)),
                            ));
                        }
                        Ok(Ty::Angka)
                    }
                }
            }
            ExprKind::Binary { op, left, right } => {
                let l = self.check_expr(left)?;
                let r = self.check_expr(right)?;
                self.binary_ty(*op, &l, &r, expr.span)
            }
            ExprKind::Ternary {
                cond,
                then_expr,
                else_expr,
            } => {
                let ct = self.check_expr(cond)?;
                if !matches!(ct, Ty::Logika | Ty::Unknown) {
                    return Err(self.err(
                        cond.span,
                        format!("syarat ternary kudu logika, dudu {}", ct.name(self.program)),
                    ));
                }
                let a = self.check_expr(then_expr)?;
                let b = self.check_expr(else_expr)?;
                Ok(join(&a, &b))
            }
            ExprKind::Logical { op, left, right } => {
                let l = self.check_expr(left)?;
                let r = self.check_expr(right)?;
                for (t, e) in [(&l, left.as_ref()), (&r, right.as_ref())] {
                    if !matches!(t, Ty::Logika | Ty::Unknown) {
                        return Err(self.err(
                            e.span,
                            format!("logika butuh logika, dudu {}", t.name(self.program)),
                        ));
                    }
                }
                let _ = op;
                Ok(Ty::Logika)
            }
            ExprKind::Assign { op, target, value } => self.check_assign(op, target, value, expr.span),
            ExprKind::Call { callee, args, named } => {
                self.check_call_with_named(callee, args, named, expr.span)
            }
            ExprKind::Index { object, index } => {
                let o = self.check_expr(object)?;
                let i = self.check_expr(index)?;
                match (&o, &i) {
                    (Ty::Larik(t), _) => {
                        self.require_index(&i, index.span, "larik")?;
                        Ok((**t).clone())
                    }
                    (Ty::Teks, _) => {
                        self.require_index(&i, index.span, "teks")?;
                        Ok(Ty::Teks)
                    }
                    (Ty::Objek, _) => {
                        if !matches!(i, Ty::Teks | Ty::Unknown) {
                            return Err(self.err(
                                index.span,
                                format!("kunci objek kudu teks, dudu {}", i.name(self.program)),
                            ));
                        }
                        Ok(Ty::Unknown)
                    }
                    (Ty::Unknown, _) => Ok(Ty::Unknown),
                    (other, _) => Err(self.err(
                        object.span,
                        format!("indeks butuh larik, teks, utawa objek, dudu {}", other.name(self.program)),
                    )),
                }
            }
            ExprKind::Slice {
                object,
                start,
                end,
                ..
            } => {
                let o = self.check_expr(object)?;
                if let Some(s) = start {
                    let st = self.check_expr(s)?;
                    self.require_index(&st, s.span, "slice")?;
                }
                if let Some(e) = end {
                    let et = self.check_expr(e)?;
                    self.require_index(&et, e.span, "slice")?;
                }
                match o {
                    Ty::Larik(_) | Ty::Teks | Ty::Unknown => Ok(o),
                    other => Err(self.err(
                        object.span,
                        format!("slice butuh larik utawa teks, dudu {}", other.name(self.program)),
                    )),
                }
            }
            ExprKind::Range { start, end, .. } => {
                let s = self.check_expr(start)?;
                let e = self.check_expr(end)?;
                for (t, ex) in [(&s, start.as_ref()), (&e, end.as_ref())] {
                    if !matches!(t, Ty::Angka | Ty::Unknown) {
                        return Err(self.err(
                            ex.span,
                            format!("range butuh angka, dudu {}", t.name(self.program)),
                        ));
                    }
                }
                Ok(Ty::Larik(Box::new(Ty::Angka)))
            }
            ExprKind::Field { object, field } => self.field_ty(object, field, expr.span),
            ExprKind::New { class, args } => {
                let ty = self.resolve_annotation(self.module, class, expr.span)?;
                let key = match ty {
                    Ty::Instance(k) => k,
                    _ => {
                        return Err(self.err(
                            expr.span,
                            format!("'{}' dudu golongan", class),
                        ));
                    }
                };
                let mut arg_tys = Vec::new();
                for a in args {
                    arg_tys.push(self.check_expr(a)?);
                }
                if let Some(sig) = self.find_method(key, "anyar") {
                    self.check_call_args(&format!("anyar {}", class), &sig, args, &arg_tys, expr.span)?;
                } else if !args.is_empty() {
                    return Err(self.err(
                        expr.span,
                        format!("golongan '{}' ora duwe konstruktor anyar", class),
                    ));
                }
                Ok(Ty::Instance(key))
            }
            ExprKind::SuperCall { args } => {
                let Some(cid) = self.self_class else {
                    return Err(self.err(expr.span, "turunan() mung kena ing njero metode"));
                };
                let chain = self.class_chain(cid);
                let Some(parent) = chain.get(1).copied() else {
                    return Err(self.err(expr.span, "kelas iki ora duwe kelas induk"));
                };
                let mut arg_tys = Vec::new();
                for a in args {
                    arg_tys.push(self.check_expr(a)?);
                }
                if let Some(sig) = self.find_method(parent, "anyar") {
                    self.check_call_args("turunan", &sig, args, &arg_tys, expr.span)?;
                } else if !args.is_empty() {
                    return Err(self.err(expr.span, "kelas induk ora duwe konstruktor anyar"));
                }
                Ok(Ty::Kosong)
            }
            ExprKind::SuperMethod { name, args } => {
                let Some(cid) = self.self_class else {
                    return Err(self.err(expr.span, "turunan.metode() mung kena ing njero metode"));
                };
                let chain = self.class_chain(cid);
                let Some(parent) = chain.get(1).copied() else {
                    return Err(self.err(expr.span, "kelas iki ora duwe kelas induk"));
                };
                let sig = self
                    .find_method(parent, name)
                    .ok_or_else(|| self.err(expr.span, format!("kelas induk ora duwe metode '{}'", name)))?;
                let mut arg_tys = Vec::new();
                for a in args {
                    arg_tys.push(self.check_expr(a)?);
                }
                self.check_call_args(name, &sig, args, &arg_tys, expr.span)
            }
            ExprKind::Cast { expr, target, .. } => {
                self.check_expr(expr)?;
                self.resolve_annotation(self.module, target, expr.span)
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
                Ok(Ty::Larik(Box::new(Ty::Unknown)))
            }
            ExprKind::Lambda {
                params,
                ret_type,
                body,
            } => {
                let ret_ann = match ret_type {
                    Some(t) => self.resolve_annotation(self.module, t, expr.span)?,
                    None => Ty::Unknown,
                };
                let annotated = ret_type.is_some();
                self.push_scope();
                let old_self = self.self_class.take();
                let old_in_fn = self.in_function;
                let old_ret = std::mem::replace(&mut self.ret_ty, ret_ann.clone());
                let old_ann = self.ret_annotated;
                self.ret_annotated = annotated;
                let old_returns = std::mem::take(&mut self.return_types);
                let old_unsafe = self.unsafe_depth;
                self.unsafe_depth = 0;
                let old_loop = self.loop_depth;
                self.loop_depth = 0;
                let old_labels = std::mem::take(&mut self.loop_labels);
                let old_pending = self.pending_label.take();
                self.in_function = true;

                let mut param_tys = Vec::new();
                let mut result: Result<()> = Ok(());
                for p in params {
                    if p.default.is_some() || p.variadic {
                        result = Err(self.err(
                            p.span,
                            "lambda durung ndhukung param gawan utawa variadic",
                        ));
                        break;
                    }
                    let ty = match &p.type_ann {
                        Some(ann) => match self.resolve_annotation(self.module, ann, p.span) {
                            Ok(t) => t,
                            Err(e) => {
                                result = Err(e);
                                break;
                            }
                        },
                        None => Ty::Unknown,
                    };
                    param_tys.push(ty.clone());
                    if let Err(e) = self.declare(&p.name, ty, false, p.span) {
                        result = Err(e);
                        break;
                    }
                }
                if result.is_ok() {
                    result = self.check_block(body);
                }

                let returns = std::mem::take(&mut self.return_types);
                let inferred = if annotated {
                    ret_ann
                } else if returns.is_empty() {
                    Ty::Kosong
                } else {
                    returns
                        .into_iter()
                        .fold(Ty::Unknown, |acc, t| join(&acc, &t))
                };

                self.pop_scope();
                self.self_class = old_self;
                self.in_function = old_in_fn;
                self.ret_ty = old_ret;
                self.ret_annotated = old_ann;
                self.return_types = old_returns;
                self.unsafe_depth = old_unsafe;
                self.loop_depth = old_loop;
                self.loop_labels = old_labels;
                self.pending_label = old_pending;

                result?;
                Ok(Ty::Fungsi {
                    params: param_tys,
                    ret: Box::new(inferred),
                })
            }
            ExprKind::TypeOf(inner) => {
                self.check_expr(inner)?;
                Ok(Ty::Teks)
            }
            ExprKind::Await(inner) => {
                let t = self.check_expr(inner)?;
                match t {
                    Ty::Janji(inner_ty) => Ok(*inner_ty),
                    Ty::Unknown => Ok(Ty::Unknown),
                    other => Err(self.err(
                        inner.span,
                        format!("enteni butuh janji, dudu {}", other.name(self.program)),
                    )),
                }
            }
            ExprKind::Promise(inner) => {
                let t = self.check_expr(inner)?;
                if t.is_pinjaman() {
                    return Err(self.err(inner.span, "referensi ora kena dijanjikake"));
                }
                Ok(Ty::Janji(Box::new(t)))
            }
            ExprKind::Address(inner) => {
                if self.unsafe_depth == 0 {
                    return Err(self.err(
                        expr.span,
                        "'alamat' mung kena ing blok baku; gunakake 'pinjam' kanggo referensi aman",
                    ));
                }
                match &inner.kind {
                    ExprKind::Ident(_) | ExprKind::Index { .. } | ExprKind::Field { .. } => {}
                    _ => {
                        return Err(self.err(
                            inner.span,
                            "'alamat' butuh variabel, indeks, utawa field",
                        ));
                    }
                }
                self.check_expr(inner)?;
                Ok(Ty::Penunjuk)
            }
            ExprKind::Deref(inner) => {
                let t = self.check_expr(inner)?;
                match t {
                    Ty::Pinjaman { inner, .. } => Ok(*inner),
                    Ty::Penunjuk => {
                        if self.unsafe_depth == 0 {
                            return Err(self.err(
                                expr.span,
                                "'referensi' penunjuk mentah mung kena ing blok baku; gunakake 'pinjam'",
                            ));
                        }
                        Ok(Ty::Unknown)
                    }
                    Ty::Unknown => Ok(Ty::Unknown),
                    other => Err(self.err(
                        inner.span,
                        format!("referensi butuh pinjaman utawa penunjuk, dudu {}", other.name(self.program)),
                    )),
                }
            }
            ExprKind::Borrow { mutable, expr: inner } => {
                self.check_borrow(*mutable, inner, expr.span)
            }
        }
    }

    fn require_index(&self, ty: &Ty, span: Span, what: &str) -> Result<()> {
        if matches!(ty, Ty::Angka | Ty::Unknown) {
            Ok(())
        } else {
            Err(self.err(
                span,
                format!("indeks {} kudu angka, dudu {}", what, ty.name(self.program)),
            ))
        }
    }

    fn ident_ty(&mut self, name: &str, span: Span) -> Result<Ty> {
        if let Some(local) = self.lookup_local(name) {
            return Ok(local.ty);
        }
        let sym = self.symbol_for(name, span)?;
        if let Some(sym) = sym {
            if let Some((ty, _)) = self.global_info(sym) {
                return Ok(ty);
            }
            return Err(self.err(span, format!("'{}' dudu variabel", name)));
        }
        if self.program.is_import_alias(self.module, name) {
            return Err(self.err(
                span,
                format!("'{}' iku paket; gunakake {}.jeneng", name, name),
            ));
        }
        Err(self.err(span, format!("variabel '{}' ora ditemokake", name)))
    }

    fn field_ty(&mut self, object: &Expr, field: &str, span: Span) -> Result<Ty> {
        if let ExprKind::Ident(ns) = &object.kind {
            if self.lookup_local(ns).is_none() && self.var_info_for_name(ns).is_none() {
                if let Some(Symbol::Enum { module, item }) = self.symbol_for(ns, span)? {
                    let key = EnumKey { module, item };
                    let decl = self
                        .program
                        .enumeration(key)
                        .ok_or_else(|| self.err(span, "pilihan ora ditemokake"))?;
                    if decl.variants.iter().any(|v| v.name == *field) {
                        return Ok(Ty::Pilihan(key));
                    }
                    return Err(self.err(
                        span,
                        format!("pilihan '{}' ora duwe varian '{}'", ns, field),
                    ));
                }
                if let Some(sym) = self.program.resolve_qualified(self.module, ns, field).map_err(|d| self.conv(span, d))? {
                    if let Some((ty, _)) = self.global_info(sym) {
                        return Ok(ty);
                    }
                    return Err(self.err(span, format!("'{}.{}' dudu nilai", ns, field)));
                }
            }
        }
        let o = self.check_expr(object)?;
        match o {
            Ty::Instance(key) => match self.find_field(key, field) {
                Some((ty, _, _)) => Ok(ty),
                None => Err(self.err(span, format!("golongan iki ora duwe field '{}'", field))),
            },
            Ty::Objek | Ty::Unknown => Ok(Ty::Unknown),
            other => Err(self.err(
                object.span,
                format!("field butuh golongan utawa objek, dudu {}", other.name(self.program)),
            )),
        }
    }

    fn binary_ty(&self, op: BinOp, l: &Ty, r: &Ty, span: Span) -> Result<Ty> {
        let both_num = l.is_numeric() && r.is_numeric();
        let one_unknown = l.is_unknown() || r.is_unknown();
        match op {
            BinOp::Add => {
                if one_unknown {
                    return Ok(Ty::Unknown);
                }
                if matches!(l, Ty::Teks) || matches!(r, Ty::Teks) {
                    return Ok(Ty::Teks);
                }
                if let (Ty::Larik(a), Ty::Larik(b)) = (l, r) {
                    return Ok(Ty::Larik(Box::new(join(a, b))));
                }
                if both_num {
                    return Ok(numeric_join(l, r));
                }
                Err(self.err(
                    span,
                    format!(
                        "+ butuh angka, teks, utawa larik; dudu {} lan {}",
                        l.name(self.program),
                        r.name(self.program)
                    ),
                ))
            }
            BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Mod | BinOp::Pow => {
                if !both_num {
                    return Err(self.err(
                        span,
                        format!(
                            "operasi aritmetika butuh angka; dudu {} lan {}",
                            l.name(self.program),
                            r.name(self.program)
                        ),
                    ));
                }
                if one_unknown {
                    Ok(Ty::Unknown)
                } else {
                    Ok(numeric_join(l, r))
                }
            }
            BinOp::Eq | BinOp::Ne => Ok(Ty::Logika),
            BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                let ok = (l.is_numeric() && r.is_numeric())
                    || (matches!(l, Ty::Teks) && matches!(r, Ty::Teks))
                    || l.is_unknown()
                    || r.is_unknown();
                if ok {
                    Ok(Ty::Logika)
                } else {
                    Err(self.err(
                        span,
                        format!(
                            "perbandingan butuh angka utawa teks; dudu {} lan {}",
                            l.name(self.program),
                            r.name(self.program)
                        ),
                    ))
                }
            }
            BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor | BinOp::Shl | BinOp::Shr => {
                let ok = matches!(l, Ty::Angka | Ty::Unknown | Ty::Logika)
                    && matches!(r, Ty::Angka | Ty::Unknown | Ty::Logika);
                if ok {
                    Ok(Ty::Angka)
                } else {
                    Err(self.err(
                        span,
                        format!(
                            "operasi bit butuh angka; dudu {} lan {}",
                            l.name(self.program),
                            r.name(self.program)
                        ),
                    ))
                }
            }
            BinOp::In => {
                match r {
                    Ty::Larik(t) => {
                        if !l.is_unknown() && !self.compatible(l, t) {
                            return Err(self.err(
                                span,
                                format!(
                                    "nilai ing larik kudu {}, dudu {}",
                                    t.name(self.program),
                                    l.name(self.program)
                                ),
                            ));
                        }
                    }
                    Ty::Teks => {
                        if !matches!(l, Ty::Teks | Ty::Unknown) {
                            return Err(self.err(
                                span,
                                format!("teks ing teks kudu teks, dudu {}", l.name(self.program)),
                            ));
                        }
                    }
                    Ty::Objek => {
                        if !matches!(l, Ty::Teks | Ty::Unknown) {
                            return Err(self.err(
                                span,
                                format!("kunci ing objek kudu teks, dudu {}", l.name(self.program)),
                            ));
                        }
                    }
                    Ty::Unknown => {}
                    other => {
                        return Err(self.err(
                            span,
                            format!("'ing' butuh larik, teks, utawa objek, dudu {}", other.name(self.program)),
                        ));
                    }
                }
                Ok(Ty::Logika)
            }
        }
    }

    fn check_borrow(&mut self, mutable: bool, inner: &Expr, span: Span) -> Result<Ty> {
        let Some(root) = self.root_var(inner) else {
            return Err(self.err(span, "'pinjam' butuh variabel, indeks, utawa field"));
        };
        let Some(info) = self.var_info_for_name(&root) else {
            // `iki` sebagai root tidak didukung pinjaman implisit.
            return Err(self.err(span, format!("variabel '{}' ora ditemokake kanggo dipinjam", root)));
        };
        if matches!(info.ty, Ty::Penunjuk) {
            return Err(self.err(span, "penunjuk mentah ora kena dipinjam; gunakake ing blok baku"));
        }
        if info.ty.is_pinjaman() {
            return Err(self.err(span, "referensi ora kena dipinjam maneh"));
        }
        if mutable && !info.mutable {
            return Err(self.err(
                span,
                format!("'{}' iku saklek, ora kena dipinjam muwani", root),
            ));
        }
        let inner_ty = self.check_expr(inner)?;
        Ok(Ty::Pinjaman {
            mutable,
            inner: Box::new(inner_ty),
        })
    }

    fn check_assign(
        &mut self,
        op: &AssignOp,
        target: &Expr,
        value: &Expr,
        _span: Span,
    ) -> Result<Ty> {
        match &target.kind {
            ExprKind::Ident(name) => {
                let value_ty = self.check_expr(value)?;
                if value_ty.is_pinjaman() && !matches!(value.kind, ExprKind::Borrow { .. }) {
                    return Err(self.err(
                        value.span,
                        format!(
                            "referensi '{}' mung kena ditugasi saka 'pinjam'",
                            name
                        ),
                    ));
                }
                if let Some(local) = self.lookup_local(name) {
                    if !local.mutable {
                        return Err(self.err(
                            target.span,
                            format!("variabel '{}' iku saklek", name),
                        ));
                    }
                    let combined = self.assign_result(op, &local.ty, &value_ty, target.span)?;
                    self.check_assignable(&combined, &local.ty.clone(), target.span, &format!("variabel '{}'", name))?;
                    if local.ty.is_unknown() {
                        self.refine_local(name, combined.clone());
                    }
                    return Ok(combined);
                }
                let sym = self.symbol_for(name, target.span)?;
                let Some(sym) = sym else {
                    return Err(self.err(target.span, format!("variabel '{}' ora ditemokake", name)));
                };
                let Some((global_ty, mutable)) = self.global_info(sym) else {
                    return Err(self.err(target.span, format!("'{}' dudu variabel", name)));
                };
                if !mutable {
                    return Err(self.err(
                        target.span,
                        format!("'{}' iku saklek", name),
                    ));
                }
                let combined = self.assign_result(op, &global_ty, &value_ty, target.span)?;
                self.check_assignable(&combined, &global_ty, target.span, &format!("variabel '{}'", name))?;
                if global_ty.is_unknown() {
                    self.globals.insert((sym.module(), sym.item()), combined.clone());
                }
                Ok(combined)
            }
            ExprKind::Index { object, index } => {
                let o = self.check_expr(object)?;
                let i = self.check_expr(index)?;
                let value_ty = self.check_expr(value)?;
                if value_ty.is_pinjaman() {
                    return Err(self.err(value.span, "referensi ora kena disimpen ing larik"));
                }
                match &o {
                    Ty::Larik(t) => {
                        self.require_index(&i, index.span, "larik")?;
                        let combined = self.assign_result(op, t, &value_ty, target.span)?;
                        self.check_assignable(&combined, t, value.span, "elemen larik")?;
                        Ok(value_ty)
                    }
                    Ty::Objek => {
                        if !matches!(i, Ty::Teks | Ty::Unknown) {
                            return Err(self.err(
                                index.span,
                                format!("kunci objek kudu teks, dudu {}", i.name(self.program)),
                            ));
                        }
                        Ok(value_ty)
                    }
                    Ty::Unknown => Ok(value_ty),
                    other => Err(self.err(
                        object.span,
                        format!("indeks butuh larik utawa objek, dudu {}", other.name(self.program)),
                    )),
                }
            }
            ExprKind::Field { object, field } => {
                // Global lintas modul: ns.field
                if let ExprKind::Ident(ns) = &object.kind {
                    if self.lookup_local(ns).is_none() && self.var_info_for_name(ns).is_none() {
                        if let Some(sym) = self
                            .program
                            .resolve_qualified(self.module, ns, field)
                            .map_err(|d| self.conv(target.span, d))?
                        {
                            if let Some((global_ty, mutable)) = self.global_info(sym) {
                                if !mutable {
                                    return Err(self.err(
                                        target.span,
                                        format!("'{}.{}' iku saklek", ns, field),
                                    ));
                                }
                                let value_ty = self.check_expr(value)?;
                                let combined =
                                    self.assign_result(op, &global_ty, &value_ty, target.span)?;
                                self.check_assignable(
                                    &combined,
                                    &global_ty,
                                    target.span,
                                    &format!("'{}.{}'", ns, field),
                                )?;
                                return Ok(combined);
                            }
                        }
                    }
                }
                let o = self.check_expr(object)?;
                let value_ty = self.check_expr(value)?;
                if value_ty.is_pinjaman() {
                    return Err(self.err(value.span, "referensi ora kena disimpen ing field"));
                }
                match o {
                    Ty::Instance(key) => {
                        let (fty, mutable, _) = self
                            .find_field(key, field)
                            .ok_or_else(|| {
                                self.err(target.span, format!("golongan iki ora duwe field '{}'", field))
                            })?;
                        if !mutable {
                            return Err(self.err(
                                target.span,
                                format!("field '{}' iku saklek", field),
                            ));
                        }
                        let combined = self.assign_result(op, &fty, &value_ty, target.span)?;
                        self.check_assignable(
                            &combined,
                            &fty,
                            target.span,
                            &format!("field '{}'", field),
                        )?;
                        Ok(combined)
                    }
                    Ty::Objek | Ty::Unknown => Ok(value_ty),
                    other => Err(self.err(
                        object.span,
                        format!("field butuh golongan utawa objek, dudu {}", other.name(self.program)),
                    )),
                }
            }
            _ => Err(self.err(target.span, "target assignment ora valid")),
        }
    }

    fn assign_result(
        &self,
        op: &AssignOp,
        current: &Ty,
        rhs: &Ty,
        span: Span,
    ) -> Result<Ty> {
        match op {
            AssignOp::Assign => Ok(rhs.clone()),
            AssignOp::Add => self.binary_ty(BinOp::Add, current, rhs, span),
            AssignOp::Sub => self.binary_ty(BinOp::Sub, current, rhs, span),
            AssignOp::Mul => self.binary_ty(BinOp::Mul, current, rhs, span),
            AssignOp::Div => self.binary_ty(BinOp::Div, current, rhs, span),
            AssignOp::Mod => self.binary_ty(BinOp::Mod, current, rhs, span),
        }
    }

    fn check_call_with_named(
        &mut self,
        callee: &Expr,
        args: &[Expr],
        named: &[NamedArg],
        span: Span,
    ) -> Result<Ty> {
        if named.is_empty() {
            return self.check_call(callee, args, span);
        }
        match &callee.kind {
            ExprKind::Ident(name) => {
                if let Some(Ok(Some(sym))) = Some(self.program.lookup_symbol(self.module, name)) {
                    if matches!(sym, Symbol::Function { .. }) {
                        let func = self
                            .program
                            .function(sym)
                            .ok_or_else(|| self.err(span, "fungsi ora ditemokake"))?
                            .clone();
                        let reordered = crate::program::bind_named_args(&func.params, args, named)
                            .map_err(|m| self.err(span, m))?;
                        return self.check_call(callee, &reordered, span);
                    }
                }
                for n in named {
                    self.check_expr(&n.value)?;
                }
                Ok(Ty::Unknown)
            }
            ExprKind::Field { object, field } => {
                let object_ty = self.check_expr(object)?;
                if let Ty::Instance(key) = object_ty {
                    let method = self
                        .program
                        .class(key)
                        .and_then(|c| c.methods.iter().find(|m| m.name == *field))
                        .cloned();
                    if let Some(method) = method {
                        let _ = method;
                        return Err(self.err(
                            span,
                            format!(
                                "metode kelas '{}' ora ndhukung argumen jeneng; gunakake posisional",
                                field
                            ),
                        ));
                    }
                    return Err(self.err(
                        span,
                        format!("golongan iki ora duwe metode '{}'", field),
                    ));
                }
                for n in named {
                    self.check_expr(&n.value)?;
                }
                Ok(Ty::Unknown)
            }
            _ => {
                for n in named {
                    self.check_expr(&n.value)?;
                }
                Ok(Ty::Unknown)
            }
        }
    }

    fn check_call(
        &mut self,
        callee: &Expr,
        args: &[Expr],
        span: Span,
    ) -> Result<Ty> {
        match &callee.kind {
            ExprKind::Ident(name) => {
                if let Some(info) = self.var_info_for_name(name) {
                    if let Ty::Fungsi { params, ret } = info.ty {
                        return self.check_fn_call(&params, *ret, args, span);
                    }
                    if info.ty.is_unknown() {
                        for a in args {
                            self.check_expr(a)?;
                        }
                        return Ok(Ty::Unknown);
                    }
                    return Err(self.err(span, format!("'{}' dudu fungsi", name)));
                }
                let sym = self.symbol_for(name, span)?;
                if let Some(sym) = sym {
                    return match sym {
                        Symbol::Function { .. } => {
                            let sig = self
                                .funcs
                                .get(&(sym.module(), sym.item()))
                                .cloned()
                                .ok_or_else(|| self.err(span, "fungsi ora ditemokake"))?;
                            let mut arg_tys = Vec::new();
                            for a in args {
                                arg_tys.push(self.check_expr(a)?);
                            }
                            self.check_call_args(name, &sig, args, &arg_tys, span)
                        }
                        _ => Err(self.err(span, format!("'{}' dudu fungsi", name))),
                    };
                }
                if self.program.is_import_alias(self.module, name) {
                    return Err(self.err(
                        span,
                        format!("'{}' iku paket; gunakake {}.jeneng", name, name),
                    ));
                }
                if lang::is_builtin_function(name) {
                    if let Some(ty) = self.check_builtin(name, args, span)? {
                        return Ok(ty);
                    }
                }
                Err(self.err(span, format!("fungsi '{}' ora ditemokake", name)))
            }
            ExprKind::Field { object, field } => {
                if let ExprKind::Ident(ns) = &object.kind {
                    if self.lookup_local(ns).is_none() && self.var_info_for_name(ns).is_none() {
                        if let Some(sym) = self
                            .program
                            .resolve_qualified(self.module, ns, field)
                            .map_err(|d| self.conv(span, d))?
                        {
                            return match sym {
                                Symbol::Function { .. } => {
                                    let sig = self
                                        .funcs
                                        .get(&(sym.module(), sym.item()))
                                        .cloned()
                                        .ok_or_else(|| self.err(span, "fungsi ora ditemokake"))?;
                                    let mut arg_tys = Vec::new();
                                    for a in args {
                                        arg_tys.push(self.check_expr(a)?);
                                    }
                                    self.check_call_args(field, &sig, args, &arg_tys, span)
                                }
                                _ => Err(self.err(span, format!("'{}.{}' dudu fungsi", ns, field))),
                            };
                        }
                    }
                }
                let o = self.check_expr(object)?;
                let mut arg_tys = Vec::new();
                for a in args {
                    arg_tys.push(self.check_expr(a)?);
                }
                match o {
                    Ty::Instance(key) => {
                        if let Some(sig) = self.find_method(key, field) {
                            self.check_call_args(field, &sig, args, &arg_tys, span)
                        } else if self.find_field(key, field).is_some() {
                            Err(self.err(span, format!("'{}' dudu metode", field)))
                        } else {
                            Err(self.err(span, format!("golongan iki ora duwe metode '{}'", field)))
                        }
                    }
                    Ty::Unknown => Ok(Ty::Unknown),
                    other => Err(self.err(
                        object.span,
                        format!("metode butuh golongan, dudu {}", other.name(self.program)),
                    )),
                }
            }
            _ => {
                let cty = self.check_expr(callee)?;
                if let Ty::Fungsi { params, ret } = cty {
                    return self.check_fn_call(&params, *ret, args, span);
                }
                Err(self.err(span, "ekspresi iki ora bisa dipanggil"))
            }
        }
    }

    fn check_fn_call(
        &mut self,
        params: &[Ty],
        ret: Ty,
        args: &[Expr],
        span: Span,
    ) -> Result<Ty> {
        if args.len() != params.len() {
            return Err(self.err(
                span,
                format!(
                    "fungsi butuh {} argumen, diwenehi {}",
                    params.len(),
                    args.len()
                ),
            ));
        }
        for (arg, want) in args.iter().zip(params) {
            let got = self.check_expr(arg)?;
            self.check_assignable(&got, want, arg.span, "argumen fungsi")?;
        }
        Ok(ret)
    }

    fn check_builtin(
        &mut self,
        name: &str,
        args: &[Expr],
        span: Span,
    ) -> Result<Option<Ty>> {
        if !lang::is_builtin_function(name) {
            return Ok(None);
        }
        let mut tys = Vec::new();
        for a in args {
            tys.push(self.check_expr(a)?);
        }
        let arity = |want: usize, checker: &Self| -> Result<()> {
            checker.check_arity(name, args.len(), want, span)
        };
        let ty = match name {
            "jalankan" => {
                arity(1, self)?;
                Ty::Angka
            }
            "jalankan_output" => {
                arity(1, self)?;
                Ty::Teks
            }
            "py_impor" | "py_eval" => {
                arity(1, self)?;
                Ty::Unknown
            }
            "py_eksekusi" | "py_lepas" => {
                arity(1, self)?;
                Ty::Kosong
            }
            "py_teks" => {
                arity(1, self)?;
                Ty::Teks
            }
            "py_nilai" => {
                arity(1, self)?;
                Ty::Unknown
            }
            "py_ambil" => {
                arity(2, self)?;
                Ty::Unknown
            }
            "py_ana" => {
                arity(2, self)?;
                Ty::Logika
            }
            "py_jenis" => {
                arity(1, self)?;
                Ty::Teks
            }
            "py_ukur" => {
                arity(1, self)?;
                Ty::Angka
            }
            "py_repr" => {
                arity(1, self)?;
                Ty::Teks
            }
            "py_dir" => {
                arity(1, self)?;
                Ty::Larik(Box::new(Ty::Teks))
            }
            "py_panggil_kw" => {
                arity(4, self)?;
                if !matches!(tys[2], Ty::Larik(_) | Ty::Unknown) {
                    return Err(self.err(
                        args[2].span,
                        format!(
                            "py_panggil_kw butuh larik argumen, dudu {}",
                            tys[2].name(self.program)
                        ),
                    ));
                }
                if !matches!(tys[3], Ty::Objek | Ty::Unknown) {
                    return Err(self.err(
                        args[3].span,
                        format!(
                            "py_panggil_kw butuh objek kwargs, dudu {}",
                            tys[3].name(self.program)
                        ),
                    ));
                }
                Ty::Unknown
            }
            "py_panggil" => {
                arity(3, self)?;
                if !matches!(tys[2], Ty::Larik(_) | Ty::Unknown) {
                    return Err(self.err(
                        args[2].span,
                        format!(
                            "py_panggil butuh larik argumen, dudu {}",
                            tys[2].name(self.program)
                        ),
                    ));
                }
                Ty::Unknown
            }
            "py_set" => {
                arity(3, self)?;
                Ty::Kosong
            }
            "omong" | "raimu" => Ty::Kosong,
            "takon" => {
                if args.len() > 1 {
                    return Err(self.err(span, "takon() butuh 0 utawa 1 argumen"));
                }
                Ty::Teks
            }
            "dawa" => {
                arity(1, self)?;
                match &tys[0] {
                    Ty::Larik(_) | Ty::Teks | Ty::Objek | Ty::Unknown | Ty::Instance(_) => {}
                    other => {
                        return Err(self.err(
                            args[0].span,
                            format!("dawa() butuh teks, larik, utawa objek, dudu {}", other.name(self.program)),
                        ));
                    }
                }
                Ty::Angka
            }
            "dorong" => {
                arity(2, self)?;
                if tys[1].is_pinjaman() {
                    return Err(self.err(args[1].span, "referensi ora kena disimpen ing larik"));
                }
                match &tys[0] {
                    Ty::Larik(t) => {
                        if !t.is_unknown() {
                            self.check_assignable(
                                &tys[1],
                                t,
                                args[1].span,
                                "elemen larik",
                            )?;
                        }
                        tys[0].clone()
                    }
                    Ty::Unknown => Ty::Unknown,
                    other => {
                        return Err(self.err(
                            args[0].span,
                            format!("dorong() butuh larik, dudu {}", other.name(self.program)),
                        ));
                    }
                }
            }
            "buang" => {
                arity(1, self)?;
                match &tys[0] {
                    Ty::Larik(t) => (**t).clone(),
                    Ty::Unknown => Ty::Unknown,
                    other => {
                        return Err(self.err(
                            args[0].span,
                            format!("buang() butuh larik, dudu {}", other.name(self.program)),
                        ));
                    }
                }
            }
            "kunci" => {
                arity(1, self)?;
                match &tys[0] {
                    Ty::Objek | Ty::Unknown | Ty::Instance(_) => {}
                    other => {
                        return Err(self.err(
                            args[0].span,
                            format!("kunci() butuh objek, dudu {}", other.name(self.program)),
                        ));
                    }
                }
                Ty::Larik(Box::new(Ty::Teks))
            }
            "sabar" => {
                arity(1, self)?;
                Ty::Kosong
            }
            "alokasi" => {
                arity(1, self)?;
                if self.unsafe_depth == 0 {
                    return Err(self.err(
                        span,
                        "'alokasi' mung kena ing blok baku; memori biasane dikelola aman",
                    ));
                }
                Ty::Penunjuk
            }
            "bebas" => {
                arity(1, self)?;
                if self.unsafe_depth == 0 {
                    return Err(self.err(
                        span,
                        "'bebas' mung kena ing blok baku; memori biasane dikelola aman",
                    ));
                }
                if !matches!(tys[0], Ty::Penunjuk | Ty::Unknown) {
                    return Err(self.err(
                        args[0].span,
                        format!("bebas() butuh penunjuk, dudu {}", tys[0].name(self.program)),
                    ));
                }
                Ty::Kosong
            }
            "tulis" => {
                arity(2, self)?;
                match &tys[0] {
                    Ty::Pinjaman { mutable, inner } => {
                        if !mutable {
                            return Err(self.err(
                                args[0].span,
                                "ora kena nulis liwat pinjaman sing ora muwani",
                            ));
                        }
                        if !inner.is_unknown() {
                            self.check_assignable(&tys[1], inner, args[1].span, "nilai sing ditulis")?;
                        }
                        tys[1].clone()
                    }
                    Ty::Penunjuk => {
                        if self.unsafe_depth == 0 {
                            return Err(self.err(
                                span,
                                "nulis liwat penunjuk mentah mung kena ing blok baku",
                            ));
                        }
                        tys[1].clone()
                    }
                    Ty::Unknown => tys[1].clone(),
                    other => {
                        return Err(self.err(
                            args[0].span,
                            format!("tulis() butuh pinjaman utawa penunjuk, dudu {}", other.name(self.program)),
                        ));
                    }
                }
            }
            // Teks
            "gedhe" | "cilik" | "trim" => {
                arity(1, self)?;
                self.require_text(&tys[0], args[0].span, name)?;
                Ty::Teks
            }
            "pecah" => {
                arity(2, self)?;
                self.require_text(&tys[0], args[0].span, name)?;
                self.require_text(&tys[1], args[1].span, name)?;
                Ty::Larik(Box::new(Ty::Teks))
            }
            "gabung" => {
                arity(2, self)?;
                match &tys[0] {
                    Ty::Larik(_) | Ty::Unknown => {}
                    other => {
                        return Err(self.err(
                            args[0].span,
                            format!("gabung butuh larik, dudu {}", other.name(self.program)),
                        ));
                    }
                }
                self.require_text(&tys[1], args[1].span, name)?;
                Ty::Teks
            }
            "ganti" => {
                arity(3, self)?;
                for (i, t) in tys.iter().enumerate() {
                    self.require_text(t, args[i].span, name)?;
                }
                Ty::Teks
            }
            "golek" => {
                arity(2, self)?;
                for (i, t) in tys.iter().enumerate() {
                    self.require_text(t, args[i].span, name)?;
                }
                Ty::Angka
            }
            "wiwiti" | "pungkasan" => {
                arity(2, self)?;
                for (i, t) in tys.iter().enumerate() {
                    self.require_text(t, args[i].span, name)?;
                }
                Ty::Logika
            }
            "angka_dari" => {
                arity(1, self)?;
                self.require_text(&tys[0], args[0].span, name)?;
                Ty::Angka
            }
            "desimal_dari" => {
                arity(1, self)?;
                self.require_text(&tys[0], args[0].span, name)?;
                Ty::Desimal
            }
            "kode_karakter" => {
                arity(1, self)?;
                self.require_text(&tys[0], args[0].span, name)?;
                Ty::Angka
            }
            "karakter_dari" | "byte_dari" => {
                arity(1, self)?;
                self.require_numeric(&tys[0], args[0].span, name)?;
                Ty::Teks
            }
            // Numerik
            "akar" => {
                arity(1, self)?;
                self.require_numeric(&tys[0], args[0].span, name)?;
                Ty::Desimal
            }
            "mutlak" => {
                arity(1, self)?;
                self.require_numeric(&tys[0], args[0].span, name)?;
                match tys[0] {
                    Ty::Angka => Ty::Angka,
                    Ty::Desimal => Ty::Desimal,
                    _ => Ty::Unknown,
                }
            }
            "lantai" | "langit" | "bulat" => {
                arity(1, self)?;
                self.require_numeric(&tys[0], args[0].span, name)?;
                Ty::Angka
            }
            "min" | "maks" => {
                arity(2, self)?;
                for (i, t) in tys.iter().enumerate() {
                    self.require_numeric(t, args[i].span, name)?;
                }
                numeric_join(&tys[0], &tys[1])
            }
            "sin" | "cos" | "tan" | "log" | "exp" => {
                arity(1, self)?;
                self.require_numeric(&tys[0], args[0].span, name)?;
                Ty::Desimal
            }
            "atan2" => {
                arity(2, self)?;
                self.require_numeric(&tys[0], args[0].span, name)?;
                self.require_numeric(&tys[1], args[1].span, name)?;
                Ty::Desimal
            }
            // Koleksi
            "urut" | "balik" => {
                arity(1, self)?;
                match &tys[0] {
                    Ty::Larik(t) => Ty::Larik(t.clone()),
                    Ty::Unknown => Ty::Unknown,
                    other => {
                        return Err(self.err(
                            args[0].span,
                            format!("{} butuh larik, dudu {}", name, other.name(self.program)),
                        ));
                    }
                }
            }
            "indeks" => {
                arity(2, self)?;
                match &tys[0] {
                    Ty::Larik(t) => {
                        if !t.is_unknown() && !tys[1].is_unknown() {
                            self.check_assignable(&tys[1], t, args[1].span, "nilai sing digoleki")?;
                        }
                    }
                    Ty::Unknown => {}
                    other => {
                        return Err(self.err(
                            args[0].span,
                            format!("indeks butuh larik, dudu {}", other.name(self.program)),
                        ));
                    }
                }
                Ty::Angka
            }
            "ana_kunci" | "buang_kunci" => {
                arity(2, self)?;
                match &tys[0] {
                    Ty::Objek | Ty::Instance(_) | Ty::Unknown => {}
                    other => {
                        return Err(self.err(
                            args[0].span,
                            format!("{} butuh objek, dudu {}", name, other.name(self.program)),
                        ));
                    }
                }
                self.require_text(&tys[1], args[1].span, name)?;
                Ty::Logika
            }
            "jupuk" => {
                arity(2, self)?;
                match &tys[0] {
                    Ty::Objek | Ty::Instance(_) | Ty::Unknown => {}
                    other => {
                        return Err(self.err(
                            args[0].span,
                            format!("jupuk butuh objek, dudu {}", other.name(self.program)),
                        ));
                    }
                }
                self.require_text(&tys[1], args[1].span, name)?;
                Ty::Unknown
            }
            // Berkas lan lingkungan
            "waca_berkas" => {
                arity(1, self)?;
                self.require_text(&tys[0], args[0].span, name)?;
                Ty::Teks
            }
            "tulis_berkas" => {
                arity(2, self)?;
                for (i, t) in tys.iter().enumerate() {
                    self.require_text(t, args[i].span, name)?;
                }
                Ty::Kosong
            }
            "ana_berkas" | "busak_berkas" => {
                arity(1, self)?;
                self.require_text(&tys[0], args[0].span, name)?;
                Ty::Logika
            }
            "argumen" => {
                arity(0, self)?;
                Ty::Larik(Box::new(Ty::Teks))
            }
            "env" => {
                arity(1, self)?;
                self.require_text(&tys[0], args[0].span, name)?;
                Ty::Unknown
            }
            "set_env" => {
                arity(2, self)?;
                for (i, t) in tys.iter().enumerate() {
                    self.require_text(t, args[i].span, name)?;
                }
                Ty::Logika
            }
            "direktori_kerja" => {
                arity(0, self)?;
                Ty::Teks
            }
            "ganti_direktori" => {
                arity(1, self)?;
                self.require_text(&tys[0], args[0].span, name)?;
                Ty::Logika
            }
            // Waktu lan acak
            "wektu" | "wektu_mili" => {
                arity(0, self)?;
                Ty::Angka
            }
            "acak" => {
                arity(0, self)?;
                Ty::Desimal
            }
            "acak_rentang" => {
                arity(2, self)?;
                for (i, t) in tys.iter().enumerate() {
                    if !matches!(t, Ty::Angka | Ty::Unknown) {
                        return Err(self.err(
                            args[i].span,
                            format!("acak_rentang butuh angka, dudu {}", t.name(self.program)),
                        ));
                    }
                }
                Ty::Angka
            }
            "celeng" => {
                match args.len() {
                    1 => tys[0].clone(),
                    2 => {
                        if matches!(tys[0], Ty::Kosong | Ty::Null) {
                            tys[1].clone()
                        } else {
                            tys[0].clone()
                        }
                    }
                    _ => {
                        return Err(self.err(
                            span,
                            format!("celeng() butuh 1 utawa 2 argumen, diwenehi {}", args.len()),
                        ))
                    }
                }
            }
            _ => return Ok(None),
        };
        Ok(Some(ty))
    }
}

fn pattern_ty(pat: &Pattern) -> Ty {
    match pat {
        Pattern::Wildcard | Pattern::Bind(_) => Ty::Unknown,
        Pattern::Null => Ty::Null,
        Pattern::Bool(_) => Ty::Logika,
        Pattern::Int(_) => Ty::Angka,
        Pattern::Float(_) => Ty::Desimal,
        Pattern::Text(_) => Ty::Teks,
        Pattern::Array(_) => Ty::Larik(Box::new(Ty::Unknown)),
        Pattern::Object(_) => Ty::Objek,
        Pattern::Enum { .. } => Ty::Unknown,
    }
}

fn pattern_has_bind(pat: &Pattern) -> bool {
    match pat {
        Pattern::Bind(_) => true,
        Pattern::Array(items) => items.iter().any(pattern_has_bind),
        Pattern::Object(entries) => entries.iter().any(|(_, p)| pattern_has_bind(p)),
        _ => false,
    }
}

fn join(a: &Ty, b: &Ty) -> Ty {
    if a == b {
        return a.clone();
    }
    if a.is_unknown() {
        return b.clone();
    }
    if b.is_unknown() {
        return a.clone();
    }
    if matches!(a, Ty::Null) && matches!(b, Ty::Kosong) {
        return Ty::Kosong;
    }
    if matches!(b, Ty::Null) && matches!(a, Ty::Kosong) {
        return Ty::Kosong;
    }
    if a.is_numeric() && b.is_numeric() {
        return numeric_join(a, b);
    }
    if let (Ty::Larik(x), Ty::Larik(y)) = (a, b) {
        return Ty::Larik(Box::new(join(x, y)));
    }
    if let (Ty::Janji(x), Ty::Janji(y)) = (a, b) {
        return Ty::Janji(Box::new(join(x, y)));
    }
    if let (
        Ty::Fungsi { params: pa, ret: ra },
        Ty::Fungsi { params: pb, ret: rb },
    ) = (a, b)
    {
        if pa.len() == pb.len() {
            let params = pa.iter().zip(pb).map(|(x, y)| join(x, y)).collect();
            return Ty::Fungsi {
                params,
                ret: Box::new(join(ra, rb)),
            };
        }
    }
    Ty::Unknown
}

fn numeric_join(a: &Ty, b: &Ty) -> Ty {
    if matches!(a, Ty::Desimal) || matches!(b, Ty::Desimal) {
        Ty::Desimal
    } else if matches!(a, Ty::Angka) && matches!(b, Ty::Angka) {
        Ty::Angka
    } else {
        Ty::Unknown
    }
}

fn stmts_return(stmts: &[Stmt]) -> bool {
    stmts.iter().any(stmt_returns)
}

fn stmt_returns(stmt: &Stmt) -> bool {
    match &stmt.kind {
        StmtKind::Return(_) | StmtKind::Throw(_) | StmtKind::Fatal(_) | StmtKind::Exit(_) => true,
        StmtKind::Block(body) | StmtKind::Baku(body) => stmts_return(body),
        StmtKind::Labeled { body, .. } => stmt_returns(body),
        StmtKind::If {
            then_branch,
            else_branch: Some(else_branch),
            ..
        } => stmts_return(then_branch) && stmt_returns(else_branch),
        StmtKind::Match { arms, default: Some(_), .. } => {
            !arms.is_empty() && arms.iter().all(|a| stmts_return(&a.body))
        }
        StmtKind::Try { body, finally, .. } => {
            stmts_return(body)
                || finally.as_ref().map(|f| stmts_return(f)).unwrap_or(false)
        }
        _ => false,
    }
}
