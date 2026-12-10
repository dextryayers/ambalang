//! Backend WGSL untuk subset numerik murni Ambalang.
//!
//! Ini bukan transpiler umum. Hanya fungsi tingkat atas dengan parameter dan
//! nilai balik `angka`/`desimal` yang didukung, bersama kontrol alur dasar
//! (`nek`, `muter`, assignment, dan panggilan antarfungsi tersebut). Segala
//! yang lain ditolak dengan diagnosis eksplisit, bukan diterjemahkan diamiam.
//!
//! Setiap fungsi terpilih menjadi satu entry point `@compute`. Buffer input
//! per fungsi berisi `n` nilai per invocation (n = jumlah parameter); buffer
//! output berisi satu nilai balik per invocation.

use crate::ast::*;
use crate::error::{Diag, Result};
use crate::program::{BuiltinType, Program, ResolvedType};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WT {
    I32,
    F32,
    Bool,
}

impl WT {
    fn wgsl(self) -> &'static str {
        match self {
            WT::I32 => "i32",
            WT::F32 => "f32",
            WT::Bool => "bool",
        }
    }

    fn is_numeric(self) -> bool {
        matches!(self, WT::I32 | WT::F32)
    }
}

struct FuncDef {
    func: Function,
    params: Vec<WT>,
    ret: WT,
}

pub fn generate(program: &Program, only: Option<&str>) -> Result<String> {
    let mut gen = Gen::new(program);
    gen.build()?;
    gen.emit(only)
}

struct Gen<'a> {
    program: &'a Program,
    main: usize,
    funcs: HashMap<String, FuncDef>,
    source_order: Vec<String>,
    globals: HashMap<String, WT>,
    global_lines: Vec<String>,
}

impl<'a> Gen<'a> {
    fn new(program: &'a Program) -> Self {
        Gen {
            program,
            main: program.main,
            funcs: HashMap::new(),
            source_order: Vec::new(),
            globals: HashMap::new(),
            global_lines: Vec::new(),
        }
    }

    fn err(&self, span: Span, msg: impl Into<String>) -> Diag {
        Diag::at(span, msg).with_path(self.program.module_path(self.main))
    }

    fn resolve_wt(&self, name: &str, span: Span) -> Result<WT> {
        let resolved = self
            .program
            .resolve_type(self.main, name)
            .map_err(|d| d.with_span(span).with_path(self.program.module_path(self.main)))?;
        match resolved {
            ResolvedType::Builtin(BuiltinType::Angka) => Ok(WT::I32),
            ResolvedType::Builtin(BuiltinType::Desimal) => Ok(WT::F32),
            _ => Err(self.err(
                span,
                format!("tipe '{}' ora didhukung backend WGSL (mung angka/desimal)", name),
            )),
        }
    }

    fn build(&mut self) -> Result<()> {
        let items = self.program.modules[self.main].ast.items.clone();
        for item in &items {
            if let ItemKind::Function(f) = &item.kind {
                if f.is_async {
                    return Err(self.err(
                        f.span,
                        format!("fungsi async '{}' ora didhukung backend WGSL", f.name),
                    ));
                }
                let Some(ret_ann) = &f.ret_type else {
                    return Err(self.err(
                        f.span,
                        format!(
                            "fungsi '{}' kanggo WGSL kudu duwe anotasi nilai balik angka/desimal",
                            f.name
                        ),
                    ));
                };
                let ret = self.resolve_wt(ret_ann, f.span)?;
                let mut params = Vec::new();
                for p in &f.params {
                    if p.variadic || p.default.is_some() {
                        return Err(self.err(
                            p.span,
                            "parameter default utawa variadic ora didhukung backend WGSL",
                        ));
                    }
                    let Some(ann) = &p.type_ann else {
                        return Err(self.err(
                            p.span,
                            format!(
                                "parameter '{}' kanggo WGSL kudu duwe anotasi angka/desimal",
                                p.name
                            ),
                        ));
                    };
                    params.push(self.resolve_wt(ann, p.span)?);
                }
                if params.is_empty() {
                    return Err(self.err(
                        f.span,
                        format!(
                            "fungsi '{}' kanggo WGSL butuh minimal siji parameter",
                            f.name
                        ),
                    ));
                }
                self.source_order.push(f.name.clone());
                self.funcs.insert(
                    f.name.clone(),
                    FuncDef {
                        func: f.clone(),
                        params,
                        ret,
                    },
                );
            } else if let ItemKind::Stmt(stmt) = &item.kind {
                let StmtKind::VarDecl {
                    mutable: false,
                    name,
                    type_ann,
                    init,
                } = &stmt.kind
                else {
                    continue;
                };
                let Some(init) = init else {
                    return Err(self.err(
                        stmt.span,
                        format!("global '{}' kanggo WGSL butuh nilai wiwitan", name),
                    ));
                };
                let Some((code, inferred)) = const_expr(init, &self.globals) else {
                    return Err(self.err(
                        stmt.span,
                        format!(
                            "nilai wiwitan global '{}' kanggo WGSL kudu konstanta angka/desimal/logika",
                            name
                        ),
                    ));
                };
                let ty = match type_ann {
                    Some(annotation) => self.resolve_wt(annotation, stmt.span)?,
                    None => inferred,
                };
                let code = convert(&code, inferred, ty);
                self.globals.insert(name.clone(), ty);
                self.global_lines
                    .push(format!("const g_{}: {} = {};", name, ty.wgsl(), code));
            }
        }
        if self.funcs.is_empty() {
            return Err(self.err(
                Span::new(1, 1),
                "ora ana fungsi numerik sing bisa dadi WGSL ing berkas iki",
            ));
        }
        Ok(())
    }

    fn collect(&self, roots: &[String]) -> Result<Vec<String>> {
        let mut order: Vec<String> = Vec::new();
        let mut done: HashSet<String> = HashSet::new();
        let mut visiting: HashSet<String> = HashSet::new();
        for root in roots {
            self.visit(root, &mut order, &mut done, &mut visiting)?;
        }
        Ok(order)
    }

    fn visit(
        &self,
        name: &str,
        order: &mut Vec<String>,
        done: &mut HashSet<String>,
        visiting: &mut HashSet<String>,
    ) -> Result<()> {
        if done.contains(name) {
            return Ok(());
        }
        if !visiting.insert(name.to_string()) {
            let f = &self.funcs[name].func;
            return Err(self.err(f.span, format!("rekursi '{}' ora didhukung WGSL", name)));
        }
        let callees = collect_callees(&self.funcs[name].func.body);
        for callee in callees {
            if self.funcs.contains_key(&callee) {
                self.visit(&callee, order, done, visiting)?;
            }
        }
        visiting.remove(name);
        done.insert(name.to_string());
        order.push(name.to_string());
        Ok(())
    }

    fn emit(&self, only: Option<&str>) -> Result<String> {
        let roots: Vec<String> = match only {
            Some(name) => {
                if !self.funcs.contains_key(name) {
                    return Err(self.err(
                        Span::new(1, 1),
                        format!("fungsi '{}' ora ditemokake ing berkas iki", name),
                    ));
                }
                vec![name.to_string()]
            }
            None => self.source_order.clone(),
        };
        let order = self.collect(&roots)?;
        let mut helpers = Vec::new();
        for name in &order {
            helpers.push(self.gen_function(name)?);
        }
        let mut out = String::new();
        out.push_str("// Digenerasikake dening ambalang emit-wgsl.\n");
        out.push_str("// Saben fungsi dadi entry point @compute; input n nilai per invocation.\n\n");
        for (i, name) in roots.iter().enumerate() {
            let def = &self.funcs[name];
            let in_ty = if def.params.contains(&WT::F32) {
                WT::F32
            } else {
                WT::I32
            };
            out.push_str(&format!(
                "@group(0) @binding({}) var<storage, read> ambalang_in_{}: array<{}>;\n",
                i * 2,
                name,
                in_ty.wgsl()
            ));
            out.push_str(&format!(
                "@group(0) @binding({}) var<storage, read_write> ambalang_out_{}: array<{}>;\n",
                i * 2 + 1,
                name,
                def.ret.wgsl()
            ));
        }
        out.push('\n');
        for global in &self.global_lines {
            out.push_str(global);
            out.push('\n');
        }
        if !self.global_lines.is_empty() {
            out.push('\n');
        }
        for h in &helpers {
            out.push_str(h);
            out.push('\n');
        }
        for (i, name) in roots.iter().enumerate() {
            let def = &self.funcs[name];
            let _ = i;
            out.push_str(&self.gen_entry(name, def)?);
            out.push('\n');
        }
        Ok(out)
    }

    fn gen_entry(&self, name: &str, def: &FuncDef) -> Result<String> {
        let stride = def.params.len();
        let mut args = Vec::new();
        for i in 0..stride {
            let raw = format!("ambalang_in_{}[base + {}u]", name, i);
            args.push(convert(&raw, if def.params.contains(&WT::F32) { WT::F32 } else { WT::I32 }, def.params[i]));
        }
        let mut out = String::new();
        out.push_str("@compute @workgroup_size(1)\n");
        out.push_str(&format!("fn ambalang_{}_main(@builtin(global_invocation_id) gid: vec3<u32>) {{\n", name));
        out.push_str("    let index = gid.x;\n");
        out.push_str(&format!("    let base = index * {}u;\n", stride));
        out.push_str(&format!(
            "    ambalang_out_{}[index] = ambalang_{}({});\n",
            name,
            name,
            args.join(", ")
        ));
        out.push_str("}\n");
        Ok(out)
    }

    fn gen_function(&self, name: &str) -> Result<String> {
        let def = &self.funcs[name];
        let f = &def.func;
        if !stmts_return(&f.body) {
            return Err(self.err(
                f.span,
                format!(
                    "fungsi '{}' kanggo WGSL kudu mbalek ing kabeh jalur",
                    name
                ),
            ));
        }
        let params: Vec<String> = f
            .params
            .iter()
            .zip(def.params.iter())
            .map(|(p, t)| format!("v_{}: {}", p.name, t.wgsl()))
            .collect();
        let mut gen = FnGen {
            gen: self,
            scopes: vec![HashMap::new()],
            ret: def.ret,
            lines: Vec::new(),
            indent: 1,
            temp: 0,
        };
        for (p, t) in f.params.iter().zip(def.params.iter()) {
            gen.scopes[0].insert(p.name.clone(), *t);
        }
        for stmt in &f.body {
            if let Err(d) = gen.stmt(stmt) {
                return Err(d);
            }
        }
        let body = gen.lines.join("\n");
        let mut out = String::new();
        out.push_str(&format!(
            "fn ambalang_{}({}) -> {} {{\n",
            name,
            params.join(", "),
            def.ret.wgsl()
        ));
        out.push_str(&body);
        if !body.ends_with('\n') {
            out.push('\n');
        }
        out.push_str("}\n");
        Ok(out)
    }
}

fn const_expr(expr: &Expr, globals: &HashMap<String, WT>) -> Option<(String, WT)> {
    match &expr.kind {
        ExprKind::Int(n) => Some((format!("{}", n), WT::I32)),
        ExprKind::Float(f) => Some((format!("{:?}", f), WT::F32)),
        ExprKind::Bool(b) => Some((if *b { "true" } else { "false" }.to_string(), WT::Bool)),
        ExprKind::Ident(name) => globals
            .get(name)
            .map(|ty| (format!("g_{}", name), *ty)),
        ExprKind::Unary { op, expr } => {
            let (code, ty) = const_expr(expr, globals)?;
            match op {
                UnOp::Neg if ty.is_numeric() => Some((format!("(-{})", code), ty)),
                UnOp::Pos => Some((code, ty)),
                UnOp::Not if ty == WT::Bool => Some((format!("(!{})", code), WT::Bool)),
                UnOp::BitNot if ty == WT::I32 => Some((format!("(~{})", code), WT::I32)),
                _ => None,
            }
        }
        ExprKind::Binary { op, left, right } => {
            let (l, lt) = const_expr(left, globals)?;
            let (r, rt) = const_expr(right, globals)?;
            match op {
                BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Mod | BinOp::Pow => {
                    if !lt.is_numeric() || !rt.is_numeric() {
                        return None;
                    }
                    let ty = join_num(lt, rt);
                    if *op == BinOp::Pow && ty == WT::I32 {
                        return None;
                    }
                    let sym = match op {
                        BinOp::Add => "+",
                        BinOp::Sub => "-",
                        BinOp::Mul => "*",
                        BinOp::Div => "/",
                        BinOp::Mod => "%",
                        BinOp::Pow => return Some((format!("pow({}, {})", convert(&l, lt, WT::F32), convert(&r, rt, WT::F32)), WT::F32)),
                        _ => unreachable!(),
                    };
                    Some((
                        format!(
                            "({} {} {})",
                            convert(&l, lt, ty),
                            sym,
                            convert(&r, rt, ty)
                        ),
                        ty,
                    ))
                }
                BinOp::Eq | BinOp::Ne => {
                    let ty = numeric_join_opt(lt, rt)?;
                    let sym = if *op == BinOp::Eq { "==" } else { "!=" };
                    Some((
                        format!(
                            "({} {} {})",
                            convert(&l, lt, ty),
                            sym,
                            convert(&r, rt, ty)
                        ),
                        WT::Bool,
                    ))
                }
                BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                    if !lt.is_numeric() || !rt.is_numeric() {
                        return None;
                    }
                    let ty = join_num(lt, rt);
                    let sym = match op {
                        BinOp::Lt => "<",
                        BinOp::Le => "<=",
                        BinOp::Gt => ">",
                        BinOp::Ge => ">=",
                        _ => unreachable!(),
                    };
                    Some((
                        format!(
                            "({} {} {})",
                            convert(&l, lt, ty),
                            sym,
                            convert(&r, rt, ty)
                        ),
                        WT::Bool,
                    ))
                }
                BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor | BinOp::Shl | BinOp::Shr => {
                    if lt != WT::I32 || rt != WT::I32 {
                        return None;
                    }
                    let sym = match op {
                        BinOp::BitAnd => "&",
                        BinOp::BitOr => "|",
                        BinOp::BitXor => "^",
                        BinOp::Shl => "<<",
                        BinOp::Shr => ">>",
                        _ => unreachable!(),
                    };
                    Some((format!("({} {} {})", l, sym, r), WT::I32))
                }
                BinOp::In => None,
            }
        }
        ExprKind::Logical { op, left, right } => {
            let (l, lt) = const_expr(left, globals)?;
            let (r, rt) = const_expr(right, globals)?;
            if lt != WT::Bool || rt != WT::Bool {
                return None;
            }
            let sym = match op {
                LogicalOp::And => "&&",
                LogicalOp::Or => "||",
            };
            Some((format!("({} {} {})", l, sym, r), WT::Bool))
        }
        ExprKind::Ternary {
            cond,
            then_expr,
            else_expr,
        } => {
            let (c, ct) = const_expr(cond, globals)?;
            if ct != WT::Bool {
                return None;
            }
            let (t, tt) = const_expr(then_expr, globals)?;
            let (e, et) = const_expr(else_expr, globals)?;
            if tt != et {
                return None;
            }
            Some((format!("select({}, {}, {})", e, t, c), tt))
        }
        _ => None,
    }
}

struct FnGen<'a, 'b> {
    gen: &'a Gen<'b>,
    scopes: Vec<HashMap<String, WT>>,
    ret: WT,
    lines: Vec<String>,
    indent: usize,
    temp: usize,
}

impl<'a, 'b> FnGen<'a, 'b> {
    fn err(&self, span: Span, msg: impl Into<String>) -> Diag {
        self.gen.err(span, msg)
    }

    fn line(&mut self, text: String) {
        self.lines.push(format!("{}{}", "    ".repeat(self.indent), text));
    }

    fn lookup(&self, name: &str) -> Option<WT> {
        for scope in self.scopes.iter().rev() {
            if let Some(t) = scope.get(name) {
                return Some(*t);
            }
        }
        None
    }

    fn declare(&mut self, name: String, ty: WT) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name, ty);
        }
    }

    fn fresh(&mut self, prefix: &str) -> String {
        let n = self.temp;
        self.temp += 1;
        format!("v_{}_{}", prefix, n)
    }

    fn block(&mut self, stmts: &[Stmt]) -> Result<()> {
        self.line("{".to_string());
        self.indent += 1;
        self.scopes.push(HashMap::new());
        let mut result = Ok(());
        for stmt in stmts {
            result = self.stmt(stmt);
            if result.is_err() {
                break;
            }
        }
        self.scopes.pop();
        self.indent -= 1;
        self.line("}".to_string());
        result
    }

    fn stmt(&mut self, stmt: &Stmt) -> Result<()> {
        match &stmt.kind {
            StmtKind::VarDecl {
                mutable,
                name,
                type_ann,
                init,
            } => {
                let declared = match type_ann {
                    Some(t) => Some(self.gen.resolve_wt(t, stmt.span)?),
                    None => None,
                };
                let (value_code, value_ty) = match init {
                    Some(e) => self.expr(e)?,
                    None => {
                        let ty = declared.ok_or_else(|| {
                            self.err(stmt.span, format!("variabel '{}' butuh nilai wiwitan kanggo WGSL", name))
                        })?;
                        (format!("{}()", ty.wgsl()), ty)
                    }
                };
                let ty = declared.unwrap_or(value_ty);
                let code = convert(&value_code, value_ty, ty);
                let kind = if *mutable { "var" } else { "let" };
                self.line(format!("{} v_{}: {} = {};", kind, name, ty.wgsl(), code));
                self.declare(name.clone(), ty);
                Ok(())
            }
            StmtKind::Block(body) | StmtKind::Baku(body) => self.block(body),
            StmtKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                let (code, ty) = self.expr(cond)?;
                if ty != WT::Bool {
                    return Err(self.err(cond.span, "syarat nek kanggo WGSL kudu logika"));
                }
                self.line(format!("if ({}) {{", code));
                self.indent += 1;
                self.scopes.push(HashMap::new());
                let mut result = Ok(());
                for s in then_branch {
                    result = self.stmt(s);
                    if result.is_err() {
                        break;
                    }
                }
                self.scopes.pop();
                self.indent -= 1;
                if result.is_err() {
                    return result;
                }
                match else_branch {
                    Some(else_stmt) => {
                        self.line("} else {".to_string());
                        self.indent += 1;
                        let r = self.stmt(else_stmt);
                        self.indent -= 1;
                        self.line("}".to_string());
                        r
                    }
                    None => {
                        self.line("}".to_string());
                        Ok(())
                    }
                }
            }
            StmtKind::While { cond, body } => {
                let (code, ty) = self.expr(cond)?;
                if ty != WT::Bool {
                    return Err(self.err(cond.span, "syarat muter kanggo WGSL kudu logika"));
                }
                self.line(format!("while ({}) {{", code));
                self.indent += 1;
                self.scopes.push(HashMap::new());
                let mut result = Ok(());
                for s in body {
                    result = self.stmt(s);
                    if result.is_err() {
                        break;
                    }
                }
                self.scopes.pop();
                self.indent -= 1;
                self.line("}".to_string());
                result
            }
            StmtKind::DoUntil { cond, body } => {
                self.line("loop {".to_string());
                self.indent += 1;
                self.scopes.push(HashMap::new());
                let mut result = Ok(());
                for s in body {
                    result = self.stmt(s);
                    if result.is_err() {
                        break;
                    }
                }
                if result.is_ok() {
                    result = match self.expr(cond) {
                        Ok((code, WT::Bool)) => {
                            self.line(format!("if ({}) {{ break; }}", code));
                            Ok(())
                        }
                        Ok(_) => Err(self.err(cond.span, "syarat nganti kanggo WGSL kudu logika")),
                        Err(error) => Err(error),
                    };
                }
                self.scopes.pop();
                self.indent -= 1;
                self.line("}".to_string());
                result
            }
            StmtKind::ForEach {
                key,
                value,
                iterable,
                body,
            } => {
                if key.is_some() {
                    return Err(self.err(
                        stmt.span,
                        "coli karo kunci ora didhukung backend WGSL",
                    ));
                }
                let ExprKind::Range {
                    start,
                    end,
                    inclusive,
                } = &iterable.kind
                else {
                    return Err(self.err(
                        iterable.span,
                        "coli WGSL mung ndhukung range angka",
                    ));
                };
                let (start_code, start_ty) = self.expr(start)?;
                let (end_code, end_ty) = self.expr(end)?;
                if start_ty != WT::I32 || end_ty != WT::I32 {
                    return Err(self.err(
                        iterable.span,
                        "range WGSL kudu angka bulat",
                    ));
                }
                let op = if *inclusive { "<=" } else { "<" };
                let end_name = self.fresh("range_end");
                self.line(format!("let {}: i32 = {};", end_name, end_code));
                self.line(format!(
                    "for (var v_{}: i32 = {}; v_{} {} {}; v_{} = v_{} + 1) {{",
                    value, start_code, value, op, end_name, value, value
                ));
                self.indent += 1;
                self.scopes.push(HashMap::new());
                self.declare(value.clone(), WT::I32);
                let mut result = Ok(());
                for s in body {
                    result = self.stmt(s);
                    if result.is_err() {
                        break;
                    }
                }
                self.scopes.pop();
                self.indent -= 1;
                self.line("}".to_string());
                result
            }
            StmtKind::Break => {
                self.line("break;".to_string());
                Ok(())
            }
            StmtKind::Continue => {
                self.line("continue;".to_string());
                Ok(())
            }
            StmtKind::Return(expr) => {
                let Some(e) = expr else {
                    return Err(self.err(stmt.span, "balek tanpa nilai ora didhukung WGSL"));
                };
                let (code, ty) = self.expr(e)?;
                if !ty.is_numeric() {
                    return Err(self.err(e.span, "nilai bali WGSL kudu angka"));
                }
                let code = convert(&code, ty, self.ret);
                self.line(format!("return {};", code));
                Ok(())
            }
            StmtKind::Expr(e) => match &e.kind {
                ExprKind::Assign { op, target, value } => {
                    if let ExprKind::Ident(name) = &target.kind {
                        let ty = self.lookup(name).ok_or_else(|| {
                            self.err(target.span, format!("variabel '{}' ora ditemokake", name))
                        })?;
                        let (rhs, vty) = self.expr(value)?;
                        let code = match op {
                            AssignOp::Assign => convert(&rhs, vty, ty),
                            AssignOp::Add
                            | AssignOp::Sub
                            | AssignOp::Mul
                            | AssignOp::Div
                            | AssignOp::Mod => {
                                if !ty.is_numeric() || !vty.is_numeric() {
                                    return Err(self.err(
                                        value.span,
                                        "assignment gabungan WGSL butuh angka",
                                    ));
                                }
                                let joined = join_num(ty, vty);
                                let sym = match op {
                                    AssignOp::Add => "+",
                                    AssignOp::Sub => "-",
                                    AssignOp::Mul => "*",
                                    AssignOp::Div => "/",
                                    AssignOp::Mod => "%",
                                    AssignOp::Assign => unreachable!(),
                                };
                                convert(
                                    &format!(
                                        "(v_{} {} {})",
                                        name,
                                        sym,
                                        convert(&rhs, vty, joined)
                                    ),
                                    joined,
                                    ty,
                                )
                            }
                        };
                        self.line(format!("v_{} = {};", name, code));
                        Ok(())
                    } else {
                        Err(self.err(target.span, "assignment WGSL mung kanggo variabel lokal"))
                    }
                }
                ExprKind::Call { .. } => {
                    let (code, _) = self.expr(e)?;
                    self.line(format!("_ = {};", code));
                    Ok(())
                }
                _ => Err(self.err(e.span, "statement iki ora didhukung backend WGSL")),
            },
            other => Err(self.err(
                stmt.span,
                format!("statement {:?} ora didhukung backend WGSL", std::mem::discriminant(other)),
            )),
        }
    }

    fn expr(&mut self, expr: &Expr) -> Result<(String, WT)> {
        match &expr.kind {
            ExprKind::Int(n) => {
                if *n < i32::MIN as i64 || *n > i32::MAX as i64 {
                    return Err(self.err(expr.span, "literal angka kanggo WGSL mung i32"));
                }
                Ok((format!("{}", n), WT::I32))
            }
            ExprKind::Float(f) => Ok((format!("{:?}", f), WT::F32)),
            ExprKind::Bool(b) => Ok((if *b { "true" } else { "false" }.to_string(), WT::Bool)),
            ExprKind::Ident(name) => {
                if let Some(ty) = self.lookup(name) {
                    Ok((format!("v_{}", name), ty))
                } else if let Some(ty) = self.gen.globals.get(name) {
                    Ok((format!("g_{}", name), *ty))
                } else {
                    Err(self.err(expr.span, format!("variabel '{}' ora ditemokake ing WGSL", name)))
                }
            }
            ExprKind::Unary { op, expr } => {
                let (code, ty) = self.expr(expr)?;
                match op {
                    UnOp::Neg => {
                        if !ty.is_numeric() {
                            return Err(self.err(expr.span, "- butuh angka kanggo WGSL"));
                        }
                        Ok((format!("(-{})", code), ty))
                    }
                    UnOp::Pos => Ok((code, ty)),
                    UnOp::Not => {
                        if ty != WT::Bool {
                            return Err(self.err(expr.span, "! butuh logika kanggo WGSL"));
                        }
                        Ok((format!("(!{})", code), WT::Bool))
                    }
                    UnOp::BitNot => {
                        if ty != WT::I32 {
                            return Err(self.err(expr.span, "~ butuh angka bulat kanggo WGSL"));
                        }
                        Ok((format!("(~{})", code), WT::I32))
                    }
                }
            }
            ExprKind::Binary { op, left, right } => self.binary(*op, left, right, expr.span),
            ExprKind::Ternary {
                cond,
                then_expr,
                else_expr,
            } => {
                let (c, ct) = self.expr(cond)?;
                if ct != WT::Bool {
                    return Err(self.err(cond.span, "syarat ternary WGSL kudu logika"));
                }
                let (t, tt) = self.expr(then_expr)?;
                let (e, et) = self.expr(else_expr)?;
                if tt != et {
                    return Err(self.err(expr.span, "cabang ternary WGSL kudu tipe padha"));
                }
                Ok((format!("select({}, {}, {})", e, t, c), tt))
            }
            ExprKind::Logical { op, left, right } => {
                let (l, lt) = self.expr(left)?;
                let (r, rt) = self.expr(right)?;
                if lt != WT::Bool || rt != WT::Bool {
                    return Err(self.err(expr.span, "logika kanggo WGSL kudu logika"));
                }
                let sym = match op {
                    LogicalOp::And => "&&",
                    LogicalOp::Or => "||",
                };
                Ok((format!("({} {} {})", l, sym, r), WT::Bool))
            }
            ExprKind::Call { callee, args, named } => {
                if !named.is_empty() {
                    return Err(self.err(callee.span, "argumen jeneng ora didhukung backend WGSL"));
                }
                let ExprKind::Ident(name) = &callee.kind else {
                    return Err(self.err(callee.span, "panggilan WGSL mung kanggo fungsi langsung"));
                };
                if let Some(def) = self.gen.funcs.get(name) {
                    if def.params.len() != args.len() {
                        return Err(self.err(
                            expr.span,
                            format!("fungsi '{}' salah jumlah argumen", name),
                        ));
                    }
                    let mut codes = Vec::new();
                    for (a, want) in args.iter().zip(def.params.iter()) {
                        let (code, ty) = self.expr(a)?;
                        codes.push(convert(&code, ty, *want));
                    }
                    return Ok((format!("ambalang_{}({})", name, codes.join(", ")), def.ret));
                }
                if let Some(result) = self.wgsl_builtin(name, args, expr.span)? {
                    return Ok(result);
                }
                Err(self.err(
                    callee.span,
                    format!("fungsi '{}' ora didhukung backend WGSL", name),
                ))
            }
            ExprKind::Cast { expr, target, .. } => {
                let want = self.gen.resolve_wt(target, expr.span)?;
                let (code, ty) = self.expr(expr)?;
                Ok((convert(&code, ty, want), want))
            }
            ExprKind::Cangkeman(_) => Err(self.err(
                expr.span,
                "cangkeman ora didhukung backend WGSL",
            )),
            _ => Err(self.err(expr.span, "ekspresi iki ora didhukung backend WGSL")),
        }
    }

    fn wgsl_builtin(
        &mut self,
        name: &str,
        args: &[Expr],
        span: Span,
    ) -> Result<Option<(String, WT)>> {
        let unary = match name {
            "akar" | "mutlak" | "lantai" | "langit" | "bulat" | "sin" | "cos" | "tan"
            | "log" | "exp" => true,
            _ => false,
        };
        if unary {
            if args.len() != 1 {
                return Err(self.err(span, format!("{} butuh 1 argumen", name)));
            }
            let (code, ty) = self.expr(&args[0])?;
            if !ty.is_numeric() {
                return Err(self.err(args[0].span, format!("{} butuh angka", name)));
            }
            return Ok(Some(match name {
                "akar" => (format!("sqrt({})", convert(&code, ty, WT::F32)), WT::F32),
                "mutlak" => (format!("abs({})", code), ty),
                "lantai" => (
                    format!("i32(floor({}))", convert(&code, ty, WT::F32)),
                    WT::I32,
                ),
                "langit" => (
                    format!("i32(ceil({}))", convert(&code, ty, WT::F32)),
                    WT::I32,
                ),
                "bulat" => (
                    format!("i32(round({}))", convert(&code, ty, WT::F32)),
                    WT::I32,
                ),
                "sin" => (format!("sin({})", convert(&code, ty, WT::F32)), WT::F32),
                "cos" => (format!("cos({})", convert(&code, ty, WT::F32)), WT::F32),
                "tan" => (format!("tan({})", convert(&code, ty, WT::F32)), WT::F32),
                "log" => (format!("log({})", convert(&code, ty, WT::F32)), WT::F32),
                "exp" => (format!("exp({})", convert(&code, ty, WT::F32)), WT::F32),
                _ => unreachable!(),
            }));
        }
        if name == "atan2" {
            if args.len() != 2 {
                return Err(self.err(span, "atan2 butuh 2 argumen"));
            }
            let (y, yt) = self.expr(&args[0])?;
            let (x, xt) = self.expr(&args[1])?;
            if !yt.is_numeric() || !xt.is_numeric() {
                return Err(self.err(span, "atan2 butuh angka"));
            }
            return Ok(Some((
                format!(
                    "atan2({}, {})",
                    convert(&y, yt, WT::F32),
                    convert(&x, xt, WT::F32)
                ),
                WT::F32,
            )));
        }
        if name == "min" || name == "maks" {
            if args.len() != 2 {
                return Err(self.err(span, format!("{} butuh 2 argumen", name)));
            }
            let (a, at) = self.expr(&args[0])?;
            let (b, bt) = self.expr(&args[1])?;
            if !at.is_numeric() || !bt.is_numeric() {
                return Err(self.err(span, format!("{} butuh angka", name)));
            }
            let ty = join_num(at, bt);
            let f = if name == "min" { "min" } else { "max" };
            return Ok(Some((
                format!(
                    "{}({}, {})",
                    f,
                    convert(&a, at, ty),
                    convert(&b, bt, ty)
                ),
                ty,
            )));
        }
        Ok(None)
    }

    fn binary(&mut self, op: BinOp, left: &Expr, right: &Expr, span: Span) -> Result<(String, WT)> {
        let (l, lt) = self.expr(left)?;
        let (r, rt) = self.expr(right)?;
        match op {
            BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Mod => {
                if !lt.is_numeric() || !rt.is_numeric() {
                    return Err(self.err(span, "aritmetika WGSL butuh angka"));
                }
                let ty = join_num(lt, rt);
                let sym = match op {
                    BinOp::Add => "+",
                    BinOp::Sub => "-",
                    BinOp::Mul => "*",
                    BinOp::Div => "/",
                    BinOp::Mod => "%",
                    _ => unreachable!(),
                };
                Ok((format!("({} {} {})", convert(&l, lt, ty), sym, convert(&r, rt, ty)), ty))
            }
            BinOp::Pow => {
                if !lt.is_numeric() || !rt.is_numeric() {
                    return Err(self.err(span, "** butuh angka kanggo WGSL"));
                }
                let ty = join_num(lt, rt);
                if ty == WT::I32 {
                    return Err(self.err(span, "** kanggo angka bulat ora didhukung WGSL; gunakake desimal"));
                }
                Ok((format!("pow({}, {})", convert(&l, lt, ty), convert(&r, rt, ty)), WT::F32))
            }
            BinOp::Eq | BinOp::Ne => {
                let ty = numeric_join_opt(lt, rt).ok_or_else(|| self.err(span, "perbandingan WGSL butuh angka utawa logika"))?;
                let sym = if op == BinOp::Eq { "==" } else { "!=" };
                Ok((format!("({} {} {})", convert(&l, lt, ty), sym, convert(&r, rt, ty)), WT::Bool))
            }
            BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                if !lt.is_numeric() || !rt.is_numeric() {
                    return Err(self.err(span, "perbandingan WGSL butuh angka"));
                }
                let ty = join_num(lt, rt);
                let sym = match op {
                    BinOp::Lt => "<",
                    BinOp::Le => "<=",
                    BinOp::Gt => ">",
                    BinOp::Ge => ">=",
                    _ => unreachable!(),
                };
                Ok((format!("({} {} {})", convert(&l, lt, ty), sym, convert(&r, rt, ty)), WT::Bool))
            }
            BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor | BinOp::Shl | BinOp::Shr => {
                if lt != WT::I32 || rt != WT::I32 {
                    return Err(self.err(span, "operasi bit WGSL butuh angka bulat"));
                }
                let sym = match op {
                    BinOp::BitAnd => "&",
                    BinOp::BitOr => "|",
                    BinOp::BitXor => "^",
                    BinOp::Shl => "<<",
                    BinOp::Shr => ">>",
                    _ => unreachable!(),
                };
                Ok((format!("({} {} {})", l, sym, r), WT::I32))
            }
            BinOp::In => Err(self.err(span, "'ing' ora didhukung backend WGSL")),
        }
    }
}

fn convert(code: &str, from: WT, to: WT) -> String {
    if from == to {
        code.to_string()
    } else {
        match (from, to) {
            (WT::I32, WT::F32) => format!("f32({})", code),
            (WT::F32, WT::I32) => format!("i32({})", code),
            _ => code.to_string(),
        }
    }
}

fn join_num(a: WT, b: WT) -> WT {
    if a == WT::F32 || b == WT::F32 {
        WT::F32
    } else {
        WT::I32
    }
}

fn numeric_join_opt(a: WT, b: WT) -> Option<WT> {
    if a == WT::Bool && b == WT::Bool {
        Some(WT::Bool)
    } else if a.is_numeric() && b.is_numeric() {
        Some(join_num(a, b))
    } else {
        None
    }
}

fn collect_callees(stmts: &[Stmt]) -> Vec<String> {
    let mut out = Vec::new();
    for stmt in stmts {
        collect_stmt(stmt, &mut out);
    }
    out
}

fn collect_stmt(stmt: &Stmt, out: &mut Vec<String>) {
    match &stmt.kind {
        StmtKind::VarDecl { init, .. } => {
            if let Some(e) = init {
                collect_expr(e, out);
            }
        }
        StmtKind::Block(body) | StmtKind::Baku(body) => {
            for s in body {
                collect_stmt(s, out);
            }
        }
        StmtKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            collect_expr(cond, out);
            for s in then_branch {
                collect_stmt(s, out);
            }
            if let Some(e) = else_branch {
                collect_stmt(e, out);
            }
        }
        StmtKind::While { cond, body } | StmtKind::DoUntil { cond, body } => {
            collect_expr(cond, out);
            for s in body {
                collect_stmt(s, out);
            }
        }
        StmtKind::ForEach { iterable, body, .. } => {
            collect_expr(iterable, out);
            for s in body {
                collect_stmt(s, out);
            }
        }
        StmtKind::Return(Some(e)) | StmtKind::Throw(e) | StmtKind::Fatal(e) | StmtKind::Gas(e) => {
            collect_expr(e, out);
        }
        StmtKind::Try {
            body,
            catch,
            finally,
        } => {
            for s in body {
                collect_stmt(s, out);
            }
            if let Some(c) = catch {
                for s in &c.body {
                    collect_stmt(s, out);
                }
            }
            if let Some(f) = finally {
                for s in f {
                    collect_stmt(s, out);
                }
            }
        }
        StmtKind::Match {
            value,
            arms,
            default,
        } => {
            collect_expr(value, out);
            for a in arms {
                for s in &a.body {
                    collect_stmt(s, out);
                }
            }
            if let Some(d) = default {
                for s in d {
                    collect_stmt(s, out);
                }
            }
        }
        StmtKind::Exit(Some(e)) => collect_expr(e, out),
        StmtKind::Expr(e) => collect_expr(e, out),
        _ => {}
    }
}

fn collect_expr(expr: &Expr, out: &mut Vec<String>) {
    match &expr.kind {
        ExprKind::Call { callee, args, .. } => {
            if let ExprKind::Ident(name) = &callee.kind {
                if !out.contains(name) {
                    out.push(name.clone());
                }
            }
            for a in args {
                collect_expr(a, out);
            }
        }
        ExprKind::Array(items) => {
            for i in items {
                collect_expr(i, out);
            }
        }
        ExprKind::Object(entries) => {
            for (_, v) in entries {
                collect_expr(v, out);
            }
        }
        ExprKind::Unary { expr, .. } => collect_expr(expr, out),
        ExprKind::Binary { left, right, .. } | ExprKind::Logical { left, right, .. } => {
            collect_expr(left, out);
            collect_expr(right, out);
        }
        ExprKind::Ternary {
            cond,
            then_expr,
            else_expr,
        } => {
            collect_expr(cond, out);
            collect_expr(then_expr, out);
            collect_expr(else_expr, out);
        }
        ExprKind::Assign { target, value, .. } => {
            collect_expr(target, out);
            collect_expr(value, out);
        }
        ExprKind::Index { object, index } => {
            collect_expr(object, out);
            collect_expr(index, out);
        }
        ExprKind::Slice { object, start, end, .. } => {
            collect_expr(object, out);
            if let Some(s) = start {
                collect_expr(s, out);
            }
            if let Some(e) = end {
                collect_expr(e, out);
            }
        }
        ExprKind::Range { start, end, .. } => {
            collect_expr(start, out);
            collect_expr(end, out);
        }
        ExprKind::Field { object, .. } => collect_expr(object, out),
        ExprKind::New { args, .. } => {
            for a in args {
                collect_expr(a, out);
            }
        }
        ExprKind::SuperCall { args } => {
            for a in args {
                collect_expr(a, out);
            }
        }
        ExprKind::SuperMethod { args, .. } => {
            for a in args {
                collect_expr(a, out);
            }
        }
        ExprKind::Cast { expr, .. } => collect_expr(expr, out),
        ExprKind::TypeOf(inner)
        | ExprKind::Await(inner)
        | ExprKind::Promise(inner)
        | ExprKind::Address(inner)
        | ExprKind::Deref(inner)
        | ExprKind::Borrow { expr: inner, .. } => collect_expr(inner, out),
        _ => {}
    }
}

fn stmts_return(stmts: &[Stmt]) -> bool {
    stmts.iter().any(stmt_returns)
}

fn stmt_returns(stmt: &Stmt) -> bool {
    match &stmt.kind {
        StmtKind::Return(_) => true,
        StmtKind::Block(body) | StmtKind::Baku(body) => stmts_return(body),
        StmtKind::If {
            then_branch,
            else_branch: Some(else_branch),
            ..
        } => stmts_return(then_branch) && stmt_returns(else_branch),
        StmtKind::Try { body, .. } => stmts_return(body),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::load_program;

    fn gen(source: &str) -> Result<String> {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "ambalang-wgsl-test-{}-{}",
            std::process::id(),
            n
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("prog.amb");
        std::fs::write(&path, source).unwrap();
        let program = load_program(&path)?;
        generate(&program, None)
    }

    #[test]
    fn emits_compute_entry_for_numeric_function() {
        let out = gen(
            "gawe tambah(a: angka, b: angka): angka {\n    balek a + b;\n}\n",
        )
        .expect("wgenerator");
        assert!(out.contains("fn ambalang_tambah(v_a: i32, v_b: i32) -> i32"));
        assert!(out.contains("@compute @workgroup_size(1)"));
        assert!(out.contains("ambalang_out_tambah[index] = ambalang_tambah"));
    }

    #[test]
    fn rejects_non_numeric_signature() {
        let err = gen("gawe salam(n: teks): teks {\n    balek n;\n}\n").expect_err("kudu gagal");
        assert!(err.to_string().contains("ora didhukung backend WGSL"));
    }

    #[test]
    fn supports_numeric_globals_do_until_and_atan2() {
        let out = gen(
            "saklek PI: desimal = 3.14;\ngawe f(x: desimal): desimal {\n    muwani i = 0.0;\n    nganti i >= x {\n        i += 1.0;\n    }\n    balek atan2(i, PI);\n}\n",
        )
        .expect("wgsl globals lan do-until");
        assert!(out.contains("const g_PI: f32 = 3.14;"), "{out}");
        assert!(out.contains("loop {"), "{out}");
        assert!(out.contains("break;"), "{out}");
        assert!(out.contains("atan2(v_i, g_PI)"), "{out}");
    }
}
