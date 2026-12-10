use crate::ast::*;
use crate::error::{Diag, Result};
use crate::lang;
use crate::program::{BuiltinType, ClassKey, EnumKey, Program, ResolvedType, Symbol};
use std::collections::HashMap;

const RUNTIME: &str = include_str!(concat!(env!("OUT_DIR"), "/runtime_amalgam.c"));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AccessCode {
    Public = 0,
    Private = 1,
    Protected = 2,
}

fn access_code(a: Access) -> AccessCode {
    match a {
        Access::Public => AccessCode::Public,
        Access::Private => AccessCode::Private,
        Access::Protected => AccessCode::Protected,
    }
}

fn arity_bounds(params: &[Param]) -> (usize, i64) {
    let mut min = 0;
    let mut variadic = false;
    for p in params {
        if p.variadic {
            variadic = true;
        } else if p.default.is_none() {
            min += 1;
        }
    }
    (min, if variadic { -1 } else { params.len() as i64 })
}

#[derive(Clone)]
struct TypeRef {
    resolved: ResolvedType,
    display: String,
}

#[derive(Clone)]
struct LocalVar {
    c_name: String,
    mutable: bool,
    type_ref: Option<TypeRef>,
}

enum ValueRef {
    Local(LocalVar),
    Global(GlobalRef),
}

#[derive(Clone)]
struct GlobalRef {
    c_name: String,
    mutable: bool,
    type_ref: Option<TypeRef>,
}

struct GlobalInfo {
    c_name: String,
    type_ann: Option<String>,
    span: Span,
}

struct MethodInfo {
    name: String,
    func_id: usize,
    access: Access,
    min_arity: usize,
    max_arity: i64,
}

struct ClassInfo {
    key: ClassKey,
    name: String,
    c_name: String,
    init_name: String,
    parent: Option<usize>,
    methods: Vec<MethodInfo>,
}

struct EnumInfo {
    name: String,
    c_name: String,
    variants: Vec<(String, i64)>,
}

struct LambdaInfo {
    c_name: String,
    module: usize,
    params: Vec<Param>,
    ret_type: Option<String>,
    body: Vec<Stmt>,
    captures: Vec<(String, bool)>,
    span: Span,
}

struct FuncInfo {
    c_name: String,
    body_name: Option<String>,
    module: usize,
    item: usize,
    method_of: Option<usize>,
    method_index: Option<usize>,
    min_arity: usize,
    max_arity: i64,
    is_method: bool,
    label: String,
    span: Span,
}

struct Gen<'a> {
    program: &'a Program,
    classes: Vec<ClassInfo>,
    enums: Vec<EnumInfo>,
    functions: Vec<FuncInfo>,
    lambdas: Vec<LambdaInfo>,
    globals: Vec<GlobalInfo>,
    class_by_key: HashMap<ClassKey, usize>,
    enum_by_key: HashMap<EnumKey, usize>,
    func_by_item: HashMap<(usize, usize), usize>,
    global_by_item: HashMap<(usize, usize), usize>,
    strings: Vec<Vec<u8>>,
    string_map: HashMap<Vec<u8>, usize>,
    temp_counter: usize,
    label_counter: usize,
    block_counter: usize,
    next_enum_value: i64,
}

pub fn generate(program: &Program) -> Result<String> {
    let gen = Gen::build(program)?;
    gen.generate_output()
}

impl<'a> Gen<'a> {
    fn build(program: &'a Program) -> Result<Self> {
        let mut g = Gen {
            program,
            classes: Vec::new(),
            enums: Vec::new(),
            functions: Vec::new(),
            lambdas: Vec::new(),
            globals: Vec::new(),
            class_by_key: HashMap::new(),
            enum_by_key: HashMap::new(),
            func_by_item: HashMap::new(),
            global_by_item: HashMap::new(),
            strings: Vec::new(),
            string_map: HashMap::new(),
            temp_counter: 0,
            label_counter: 0,
            block_counter: 0,
            next_enum_value: 0,
        };

        for mid in 0..program.modules.len() {
            for (idx, item) in program.modules[mid].ast.items.iter().enumerate() {
                if let ItemKind::Class(class) = &item.kind {
                    let cid = g.classes.len();
                    let c_name = format!("amba_c{}", cid);
                    let init_name = format!("amba_cf{}", cid);
                    g.classes.push(ClassInfo {
                        key: ClassKey {
                            module: mid,
                            item: idx,
                        },
                        name: class.name.clone(),
                        c_name,
                        init_name,
                        parent: None,
                        methods: Vec::new(),
                    });
                    g.class_by_key
                        .insert(ClassKey { module: mid, item: idx }, cid);
                }
            }
        }

        for mid in 0..program.modules.len() {
            for (idx, item) in program.modules[mid].ast.items.iter().enumerate() {
                if let ItemKind::Enum(e) = &item.kind {
                    let eid = g.enums.len();
                    let c_name = format!("amba_e{}", eid);
                    let mut variants = Vec::new();
                    for v in &e.variants {
                        variants.push((v.name.clone(), g.next_enum_value));
                        g.next_enum_value += 1;
                    }
                    g.enums.push(EnumInfo {
                        name: e.name.clone(),
                        c_name,
                        variants,
                    });
                    g.enum_by_key.insert(
                        EnumKey {
                            module: mid,
                            item: idx,
                        },
                        eid,
                    );
                }
            }
        }

        for mid in 0..program.modules.len() {
            for (idx, item) in program.modules[mid].ast.items.iter().enumerate() {
                if let ItemKind::Function(f) = &item.kind {
                    if f.is_decl {
                        continue;
                    }
                    let id = g.functions.len();
                    let c_name = format!("amba_f{}", id);
                    let body_name = if f.is_async {
                        Some(format!("amba_f{}_body", id))
                    } else {
                        None
                    };
                    let (min_arity, max_arity) = arity_bounds(&f.params);
                    g.functions.push(FuncInfo {
                        c_name,
                        body_name,
                        module: mid,
                        item: idx,
                        method_of: None,
                        method_index: None,
                        min_arity,
                        max_arity,
                        is_method: false,
                        label: f.name.clone(),
                        span: f.span,
                    });
                    g.func_by_item.insert((mid, idx), id);
                }
            }
        }

        for cid in 0..g.classes.len() {
            let key = g.classes[cid].key;
            let class_name = g.classes[cid].name.clone();
            let methods = g
                .program
                .class(key)
                .ok_or_else(|| Diag::new("kelas ora ditemokake"))?
                .methods
                .clone();
            for (mi, method) in methods.iter().enumerate() {
                let id = g.functions.len();
                let c_name = format!("amba_f{}", id);
                let (min_arity, max_arity) = arity_bounds(&method.params);
                g.functions.push(FuncInfo {
                    c_name,
                    body_name: None,
                    module: key.module,
                    item: key.item,
                    method_of: Some(cid),
                    method_index: Some(mi),
                    min_arity,
                    max_arity,
                    is_method: true,
                    label: format!("{}.{}", class_name, method.name),
                    span: method.span,
                });
                g.classes[cid].methods.push(MethodInfo {
                    name: method.name.clone(),
                    func_id: id,
                    access: method.access,
                    min_arity,
                    max_arity,
                });
            }
        }

        for cid in 0..g.classes.len() {
            let key = g.classes[cid].key;
            let class = g
                .program
                .class(key)
                .ok_or_else(|| Diag::new("kelas ora ditemokake"))?;
            if let Some(parent_name) = &class.parent {
                let ty = g.resolve_type(key.module, parent_name, class.span)?;
                match ty.resolved {
                    ResolvedType::Class(parent_key) => {
                        let pid = *g
                            .class_by_key
                            .get(&parent_key)
                            .ok_or_else(|| Diag::new("kelas induk ora ditemokake"))?;
                        g.classes[cid].parent = Some(pid);
                    }
                    ResolvedType::Builtin(_) | ResolvedType::Enum(_) => {
                        return Err(Diag::new(format!(
                            "induk kelas '{}' dudu kelas",
                            parent_name
                        ))
                        .with_span(class.span)
                        .with_path(program.module_path(key.module)));
                    }
                }
            }
        }

        for mid in 0..program.modules.len() {
            for (idx, item) in program.modules[mid].ast.items.iter().enumerate() {
                if let ItemKind::Stmt(Stmt {
                    kind: StmtKind::VarDecl { type_ann, .. },
                    span,
                }) = &item.kind
                {
                    let gid = g.globals.len();
                    g.globals.push(GlobalInfo {
                        c_name: format!("amba_g{}", gid),
                        type_ann: type_ann.clone(),
                        span: *span,
                    });
                    g.global_by_item.insert((mid, idx), gid);
                }
            }
        }

        Ok(g)
    }

    fn class_c_name(&self, cid: usize) -> &str {
        &self.classes[cid].c_name
    }

    fn class_init_name(&self, cid: usize) -> &str {
        &self.classes[cid].init_name
    }

    fn class_name(&self, key: ClassKey) -> Result<String> {
        self.program
            .class(key)
            .map(|c| c.name.clone())
            .ok_or_else(|| Diag::new("kelas ora ditemokake"))
    }

    fn enum_info(&self, key: EnumKey) -> Option<&EnumInfo> {
        self.enum_by_key.get(&key).map(|&eid| &self.enums[eid])
    }

    fn variant_id(&self, key: EnumKey, variant: &str) -> Option<i64> {
        self.enum_info(key)
            .and_then(|e| e.variants.iter().find(|(n, _)| n == variant).map(|(_, id)| *id))
    }

    fn resolve_type(&self, module: usize, name: &str, span: Span) -> Result<TypeRef> {
        let resolved = self
            .program
            .resolve_type(module, name)
            .map_err(|d| d.with_span(span).with_path(self.program.module_path(module)))?;
        let display = match resolved {
            ResolvedType::Builtin(b) => b.name().to_string(),
            ResolvedType::Class(key) => self.class_name(key)?,
            ResolvedType::Enum(key) => self
                .enum_info(key)
                .map(|e| e.name.clone())
                .ok_or_else(|| Diag::new("pilihan ora ditemokake"))?,
        };
        Ok(TypeRef { resolved, display })
    }

    fn next_temp(&mut self) -> String {
        let n = self.temp_counter;
        self.temp_counter += 1;
        format!("t{}", n)
    }

    fn next_label(&mut self) -> String {
        let n = self.label_counter;
        self.label_counter += 1;
        format!("L{}", n)
    }

    fn next_block(&mut self) -> String {
        let n = self.block_counter;
        self.block_counter += 1;
        format!("B{}", n)
    }

    fn intern(&mut self, s: &str) -> usize {
        let bytes = s.as_bytes().to_vec();
        if let Some(&id) = self.string_map.get(&bytes) {
            return id;
        }
        let id = self.strings.len();
        self.strings.push(bytes.clone());
        self.string_map.insert(bytes, id);
        id
    }

    fn generate_output(mut self) -> Result<String> {
        let mut class_inits = Vec::new();
        for cid in 0..self.classes.len() {
            class_inits.push(self.gen_class_init(cid)?);
        }

        let mut func_defs = Vec::new();
        for fid in 0..self.functions.len() {
            func_defs.push(self.gen_function(fid)?);
        }

        let mut module_inits = Vec::new();
        for mid in 0..self.program.modules.len() {
            module_inits.push(self.gen_module_init(mid)?);
        }

        // Lambda bisa nemokake lambda liyane nalika digawe, mula gunakake
        // indeks sing mriksa dawa saben iterasi.
        let mut lambda_defs = Vec::new();
        let mut li = 0;
        while li < self.lambdas.len() {
            lambda_defs.push(self.gen_lambda(li)?);
            li += 1;
        }

        let mut out = String::new();
        out.push_str(RUNTIME);
        out.push_str("\n\n/* ===== prototipe program ===== */\n");
        for class in &self.classes {
            out.push_str(&format!("static AmbaClass {};\n", class.c_name));
            out.push_str(&format!(
                "static void {}(AmbaValue self);\n",
                class.init_name
            ));
        }
        for func in &self.functions {
            if func.is_method {
                out.push_str(&format!(
                    "static AmbaValue {}(AmbaValue self, int argc, AmbaValue *argv);\n",
                    func.c_name
                ));
            } else {
                out.push_str(&format!(
                    "static AmbaValue {}(int argc, AmbaValue *argv);\n",
                    func.c_name
                ));
                if let Some(body) = &func.body_name {
                    out.push_str(&format!(
                        "static AmbaValue {}(int argc, AmbaValue *argv);\n",
                        body
                    ));
                }
            }
        }
        for lam in &self.lambdas {
            out.push_str(&format!(
                "static AmbaValue {}(int argc, AmbaValue *argv);\n",
                lam.c_name
            ));
        }
        for global in &self.globals {
            out.push_str(&format!("static AmbaValue {};\n", global.c_name));
        }
        for mid in 0..self.program.modules.len() {
            out.push_str(&format!("static void amba_mod{}_init(void);\n", mid));
        }

        out.push_str("\n/* ===== literal teks ===== */\n");
        for (id, bytes) in self.strings.iter().enumerate() {
            let lit = c_bytes_literal(bytes);
            out.push_str(&format!(
                "static const char amba_s{id}_data[] = {lit};\nstatic AmbaString amba_s{id} = {{ {}, amba_s{id}_data }};\n",
                bytes.len()
            ));
        }

        out.push_str("\n/* ===== inisialisasi field kelas ===== */\n");
        for code in class_inits {
            out.push_str(&code);
        }

        out.push_str("\n/* ===== metadata kelas ===== */\n");
        out.push_str(&self.gen_class_metadata());

        out.push_str("\n/* ===== metadata pilihan ===== */\n");
        for e in &self.enums {
            if !e.variants.is_empty() {
                let ids: Vec<String> = e.variants.iter().map(|(_, id)| id.to_string()).collect();
                out.push_str(&format!(
                    "static const long long {}_values[] = {{ {} }};\n",
                    e.c_name,
                    ids.join(", ")
                ));
            }
        }

        out.push_str("\n/* ===== fungsi ===== */\n");
        for code in func_defs {
            out.push_str(&code);
        }
        out.push_str("\n/* ===== fungsi anonim (lambda) ===== */\n");
        for code in lambda_defs {
            out.push_str(&code);
        }

        out.push_str("\n/* ===== inisialisasi modul ===== */\n");
        for code in module_inits {
            out.push_str(&code);
        }

        out.push_str("\nint main(int argc, char **argv) {\n");
        out.push_str("    amba_set_args(argc, argv);\n");
        for &mid in &self.program.order {
            out.push_str(&format!("    amba_mod{}_init();\n", mid));
        }
        out.push_str("    return 0;\n}\n");
        Ok(out)
    }

    fn gen_class_metadata(&self) -> String {
        let mut out = String::new();
        for class in &self.classes {
            let ast = self
                .program
                .class(class.key)
                .expect("kelas kanggo metadata");
            if !ast.fields.is_empty() {
                out.push_str(&format!(
                    "static const AmbaFieldMeta {}_fields[] = {{\n",
                    class.c_name
                ));
                for field in &ast.fields {
                    out.push_str(&format!(
                        "    {{ {}, {}, {} }},\n",
                        c_string(&field.name),
                        access_code(field.access) as u8,
                        if field.mutable { 1 } else { 0 }
                    ));
                }
                out.push_str("};\n");
            }
            if !class.methods.is_empty() {
                out.push_str(&format!(
                    "static const AmbaMethodMeta {}_methods[] = {{\n",
                    class.c_name
                ));
                for method in &class.methods {
                    let func = &self.functions[method.func_id];
                    out.push_str(&format!(
                        "    {{ {}, {}, {}, {}, {} }},\n",
                        c_string(&method.name),
                        method.min_arity,
                        method.max_arity,
                        access_code(method.access) as u8,
                        func.c_name
                    ));
                }
                out.push_str("};\n");
            }
            let fields_ptr = if ast.fields.is_empty() {
                "NULL".to_string()
            } else {
                format!("{}_fields", class.c_name)
            };
            let methods_ptr = if class.methods.is_empty() {
                "NULL".to_string()
            } else {
                format!("{}_methods", class.c_name)
            };
            let parent = match class.parent {
                Some(pid) => format!("&{}", self.class_c_name(pid)),
                None => "NULL".to_string(),
            };
            out.push_str(&format!(
                "static AmbaClass {} = {{ {}, {}, {}, {}, {}, {} }};\n",
                class.c_name,
                c_string(&class.name),
                parent,
                ast.fields.len(),
                fields_ptr,
                class.methods.len(),
                methods_ptr
            ));
        }
        out
    }

    fn gen_class_init(&mut self, cid: usize) -> Result<String> {
        let key = self.classes[cid].key;
        let class = self
            .program
            .class(key)
            .ok_or_else(|| Diag::new("kelas ora ditemokake"))?
            .clone();
        let parent = self.classes[cid].parent;
        let init_name = self.classes[cid].init_name.clone();
        let parent_init = parent.map(|pid| self.classes[pid].init_name.clone());
        let mut f = FnGen::new(self, key.module, Some(cid), false, false);
        f.indent = 1;
        if let Some(pname) = parent_init {
            f.line(format!("{}(self);", pname));
        }
        for field in &class.fields {
            let value = if let Some(init) = &field.init {
                f.expr(init)?
            } else if let Some(ann) = &field.type_ann {
                let ty = f.type_ref(ann, field.span)?;
                f.default_for_type(&ty)
            } else {
                "amba_null()".to_string()
            };
            if let Some(ann) = &field.type_ann {
                let ty = f.type_ref(ann, field.span)?;
                f.emit_type_check(&value, &ty, &format!("field {}.{}", class.name, field.name))?;
            }
            f.line(format!(
                "amba_init_field(self, {}, {});",
                c_string(&field.name),
                value
            ));
        }
        let body = f.finish();
        let mut out = String::new();
        out.push_str(&format!(
            "static void {}(AmbaValue self) {{\n",
            init_name
        ));
        out.push_str(&body);
        out.push_str("}\n");
        Ok(out)
    }

    fn gen_module_init(&mut self, mid: usize) -> Result<String> {
        let items = self.program.modules[mid].ast.items.clone();
        let mut has_try = false;
        for item in &items {
            if let ItemKind::Stmt(stmt) = &item.kind {
                if stmt_has_try(stmt) {
                    has_try = true;
                }
            }
        }
        let mut f = FnGen::new(self, mid, None, false, has_try);
        f.indent = 1;
        for (idx, item) in items.iter().enumerate() {
            if let ItemKind::Stmt(Stmt {
                kind: StmtKind::VarDecl { .. },
                ..
            }) = &item.kind
            {
                f.compile_global_decl(mid, idx)?;
            } else if let ItemKind::Stmt(stmt) = &item.kind {
                f.stmt(stmt)?;
            }
        }
        let body = f.finish();
        let mut out = String::new();
        out.push_str(&format!("static void amba_mod{}_init(void) {{\n", mid));
        out.push_str(&body);
        out.push_str("}\n");
        Ok(out)
    }

    fn gen_function(&mut self, fid: usize) -> Result<String> {
        let info = &self.functions[fid];
        let module = info.module;
        let (func, class_name) = if let Some(cid) = info.method_of {
            let key = self.classes[cid].key;
            let class = self
                .program
                .class(key)
                .ok_or_else(|| Diag::new("kelas ora ditemokake"))?;
            let method = class
                .methods
                .get(info.method_index.unwrap())
                .ok_or_else(|| Diag::new("metode ora ditemokake"))?
                .clone();
            (method, Some(class.name.clone()))
        } else {
            let item = self.program.item(module, info.item);
            if let ItemKind::Function(f) = &item.kind {
                (f.clone(), None)
            } else {
                return Err(Diag::new("fungsi ora ditemokake"));
            }
        };
        let info = &self.functions[fid];
        let c_name = info.c_name.clone();
        let body_name = info.body_name.clone();
        let label = info.label.clone();
        let min_arity = info.min_arity;
        let max_arity = info.max_arity;
        let is_method = info.is_method;
        let span = info.span;

        let mut has_try = false;
        for stmt in &func.body {
            if stmt_has_try(stmt) {
                has_try = true;
            }
        }
        let mut f = FnGen::new(
            self,
            module,
            if is_method { Some(info.method_of.unwrap()) } else { None },
            true,
            has_try,
        );
        f.is_constructor = is_method && func.name == "anyar";
        f.indent = 1;
        f.debug_function = label.clone();
        f.debug_frame(span);
        if let Some(rt) = &func.ret_type {
            f.ret_type = Some(f.type_ref(rt, span)?);
            f.ret_span = span;
        }
        f.line(format!(
            "amba_check_arity_range({}, argc, {}, {});",
            c_string(&label),
            min_arity,
            max_arity
        ));
        f.scopes.push(HashMap::new());
        for (i, param) in func.params.iter().enumerate() {
            let ty = if param.variadic {
                Some(f.larik_type_ref())
            } else if let Some(ann) = &param.type_ann {
                Some(f.type_ref(ann, param.span)?)
            } else {
                None
            };
            let cname = f.g.next_temp();
            if param.variadic {
                f.line(format!("AmbaValue {} = amba_new_array();", cname));
                let idx = f.g.next_temp();
                f.line(format!(
                    "for (int {} = {}; {} < argc; {}++) {{",
                    idx, i, idx, idx
                ));
                f.line(format!("    amba_push({}, argv[{}]);", cname, idx));
                f.line("}");
            } else if let Some(default) = &param.default {
                f.line(format!(
                    "{}AmbaValue {};",
                    if has_try { "volatile " } else { "" },
                    cname
                ));
                f.line(format!("if (argc > {}) {{", i));
                f.line(format!("    {} = argv[{}];", cname, i));
                f.line("} else {");
                f.indent += 1;
                let value = f.expr(default)?;
                f.line(format!("{} = {};", cname, value));
                f.indent -= 1;
                f.line("}");
            } else {
                f.line(format!(
                    "{}AmbaValue {} = argv[{}];",
                    if has_try { "volatile " } else { "" },
                    cname,
                    i
                ));
            }
            if let Some(ty) = &ty {
                f.emit_type_check(
                    &cname,
                    ty,
                    &format!("parameter '{}'", param.name),
                )?;
            }
            f.declare_existing(&param.name, cname, false, ty, param.span)?;
        }
        f.stmts(&func.body)?;
        if let Some(rt) = f.ret_type.clone() {
            f.emit_type_check(
                "amba_null()",
                &rt,
                &format!("nilai bali fungsi '{}'", func.name),
            )?;
        }
        f.line("return amba_null();");
        f.scopes.pop();
        let body_code = f.finish();

        let mut out = String::new();
        if let Some(body_name) = &body_name {
            out.push_str(&format!(
                "static AmbaValue {}(int argc, AmbaValue *argv) {{\n",
                body_name
            ));
            out.push_str(&body_code);
            out.push_str("}\n");
            out.push_str(&format!(
                "static AmbaValue {}(int argc, AmbaValue *argv) {{\n",
                c_name
            ));
            out.push_str(&format!(
                "    amba_check_arity_range({}, argc, {}, {});\n    return amba_async_start({}, argc, argv);\n}}\n",
                c_string(&label),
                min_arity,
                max_arity,
                body_name
            ));
        } else if is_method {
            let class_name = class_name.unwrap_or_default();
            let _ = class_name;
            out.push_str(&format!(
                "static AmbaValue {}(AmbaValue self, int argc, AmbaValue *argv) {{\n",
                c_name
            ));
            out.push_str(&body_code);
            out.push_str("}\n");
        } else {
            out.push_str(&format!(
                "static AmbaValue {}(int argc, AmbaValue *argv) {{\n",
                c_name
            ));
            out.push_str(&body_code);
            out.push_str("}\n");
        }
        Ok(out)
    }

    fn gen_lambda(&mut self, id: usize) -> Result<String> {
        let info = &self.lambdas[id];
        let module = info.module;
        let params = info.params.clone();
        let ret_type = info.ret_type.clone();
        let body = info.body.clone();
        let captures = info.captures.clone();
        let c_name = info.c_name.clone();
        let span = info.span;

        let has_try = body.iter().any(stmt_has_try);
        let mut f = FnGen::new(self, module, None, true, has_try);
        f.indent = 1;
        f.debug_function = "lambda".to_string();
        f.debug_frame(span);
        if let Some(rt) = &ret_type {
            f.ret_type = Some(f.type_ref(rt, span)?);
            f.ret_span = span;
        }
        f.line(format!(
            "amba_check_arity({}, argc, {});",
            c_string("lambda"),
            params.len()
        ));
        f.scopes.push(HashMap::new());
        for (i, (name, mutable)) in captures.iter().enumerate() {
            let cname = f.g.next_temp();
            f.line(format!("AmbaValue {} = amba_capture_jupuk({});", cname, i));
            f.declare_existing(name, cname, *mutable, None, span)?;
        }
        f.scopes.push(HashMap::new());
        for (i, param) in params.iter().enumerate() {
            let ty = match &param.type_ann {
                Some(ann) => Some(f.type_ref(ann, param.span)?),
                None => None,
            };
            let cname = f.g.next_temp();
            f.line(format!("AmbaValue {} = argv[{}];", cname, i));
            if let Some(ty) = &ty {
                f.emit_type_check(
                    &cname,
                    ty,
                    &format!("parameter '{}'", param.name),
                )?;
            }
            f.declare_existing(&param.name, cname, false, ty, param.span)?;
        }
        f.stmts(&body)?;
        if let Some(rt) = f.ret_type.clone() {
            f.emit_type_check("amba_null()", &rt, "nilai bali lambda")?;
        }
        f.line("return amba_null();");
        f.scopes.pop();
        let body_code = f.finish();

        Ok(format!(
            "static AmbaValue {}(int argc, AmbaValue *argv) {{\n{}}}\n",
            c_name, body_code
        ))
    }
}

struct PatternEmit {
    conds: Vec<String>,
    binds: Vec<(String, String)>,
}

#[derive(Clone)]
struct TryCtx {
    finally: Option<Vec<Stmt>>,
    scopes: Vec<HashMap<String, LocalVar>>,
    loop_depth: usize,
}

struct FnGen<'g, 'p> {
    g: &'g mut Gen<'p>,
    module: usize,
    buf: String,
    indent: usize,
    scopes: Vec<HashMap<String, LocalVar>>,
    self_class: Option<usize>,
    allow_return: bool,
    has_try: bool,
    is_constructor: bool,
    ret_type: Option<TypeRef>,
    ret_span: Span,
    loop_stack: Vec<(String, String, Option<String>)>,
    pending_label: Option<String>,
    try_stack: Vec<TryCtx>,
    in_finally: bool,
    finally_loop_base: usize,
    debug_function: String,
}

impl<'g, 'p> FnGen<'g, 'p> {
    fn new(
        g: &'g mut Gen<'p>,
        module: usize,
        self_class: Option<usize>,
        allow_return: bool,
        has_try: bool,
    ) -> Self {
        FnGen {
            g,
            module,
            buf: String::new(),
            indent: 0,
            scopes: Vec::new(),
            self_class,
            allow_return,
            has_try,
            is_constructor: false,
            ret_type: None,
            ret_span: Span::new(1, 1),
            loop_stack: Vec::new(),
            pending_label: None,
            try_stack: Vec::new(),
            in_finally: false,
            finally_loop_base: 0,
            debug_function: String::new(),
        }
    }

    fn finish(self) -> String {
        self.buf
    }

    fn line(&mut self, text: impl AsRef<str>) {
        for _ in 0..self.indent {
            self.buf.push_str("    ");
        }
        self.buf.push_str(text.as_ref());
        self.buf.push('\n');
    }

    fn open(&mut self) {
        self.line("{");
        self.indent += 1;
    }

    fn close(&mut self) {
        self.indent = self.indent.saturating_sub(1);
        self.line("}");
    }

    fn err(&self, span: Span, msg: impl Into<String>) -> Diag {
        Diag::at(span, msg).with_path(self.g.program.module_path(self.module))
    }

    fn conv_err(&self, span: Span, d: Diag) -> Diag {
        d.with_span(span)
            .with_path(self.g.program.module_path(self.module))
    }

    fn temp(&mut self) -> String {
        self.g.next_temp()
    }

    /// Scope sementara kanggo variabel internal komprehensi.
    fn comp_scope(&mut self, f: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        self.scopes.push(HashMap::new());
        let result = f(self);
        self.scopes.pop();
        result
    }

    fn temp_value(&mut self, expr: &str) -> String {
        let t = self.temp();
        self.line(format!("AmbaValue {} = {};", t, expr));
        t
    }

    fn temp_ptr(&mut self, expr: &str) -> String {
        let t = self.temp();
        self.line(format!("AmbaValue *{} = {};", t, expr));
        t
    }

    fn caller_expr(&self) -> String {
        match self.self_class {
            Some(cid) => format!("&{}", self.g.class_c_name(cid)),
            None => "NULL".to_string(),
        }
    }

    fn type_ref(&self, name: &str, span: Span) -> Result<TypeRef> {
        self.g.resolve_type(self.module, name, span)
    }

    fn larik_type_ref(&self) -> TypeRef {
        TypeRef {
            resolved: ResolvedType::Builtin(BuiltinType::Larik),
            display: "larik".to_string(),
        }
    }

    fn default_for_type(&self, ty: &TypeRef) -> String {
        match ty.resolved {
            ResolvedType::Builtin(b) => format!("amba_default_value({})", c_string(b.name())),
            ResolvedType::Class(_) => "amba_null()".to_string(),
            ResolvedType::Enum(key) => self
                .g
                .enum_info(key)
                .and_then(|e| e.variants.first())
                .map(|(_, id)| format!("amba_int({})", id))
                .unwrap_or_else(|| "amba_null()".to_string()),
        }
    }

    fn emit_type_check(&mut self, value: &str, ty: &TypeRef, what: &str) -> Result<()> {
        match ty.resolved {
            ResolvedType::Builtin(b) => {
                self.line(format!(
                    "amba_check_type({}, {}, NULL, {});",
                    value,
                    c_string(b.name()),
                    c_string(what)
                ));
            }
            ResolvedType::Class(key) => {
                let cid = *self
                    .g
                    .class_by_key
                    .get(&key)
                    .ok_or_else(|| self.err(self.ret_span, "kelas tipe ora ditemokake"))?;
                self.line(format!(
                    "amba_check_type({}, {}, &{}, {});",
                    value,
                    c_string(&ty.display),
                    self.g.class_c_name(cid),
                    c_string(what)
                ));
            }
            ResolvedType::Enum(key) => {
                let info = self
                    .g
                    .enum_info(key)
                    .ok_or_else(|| self.err(self.ret_span, "pilihan tipe ora ditemokake"))?;
                self.line(format!(
                    "amba_check_enum({}, {}, {}_values, {}, {});",
                    value,
                    c_string(&info.name),
                    info.c_name,
                    info.variants.len(),
                    c_string(what)
                ));
            }
        }
        Ok(())
    }

    fn declaration_prefix(&self) -> &'static str {
        if self.has_try {
            "volatile "
        } else {
            ""
        }
    }

    fn declare_existing(
        &mut self,
        name: &str,
        c_name: String,
        mutable: bool,
        type_ref: Option<TypeRef>,
        span: Span,
    ) -> Result<()> {
        if self.scopes.last().is_none() {
            return Err(self.err(span, "scope ora ana"));
        }
        if self.scopes.last().unwrap().contains_key(name) {
            return Err(self.err(span, format!("variabel '{}' dobel ing scope iki", name)));
        }
        self.scopes.last_mut().unwrap().insert(
            name.to_string(),
            LocalVar {
                c_name,
                mutable,
                type_ref,
            },
        );
        Ok(())
    }

    fn lookup_local(&self, name: &str) -> Option<LocalVar> {
        for scope in self.scopes.iter().rev() {
            if let Some(v) = scope.get(name) {
                return Some(v.clone());
            }
        }
        None
    }

    fn global_ref(&self, sym: Symbol) -> Result<Option<GlobalRef>> {
        if let Some((_name, mutable, type_ann, span)) = self.g.program.global(sym) {
            let gid = self
                .g
                .global_by_item
                .get(&(sym.module(), sym.item()))
                .copied()
                .ok_or_else(|| self.err(span, "variabel global ora ditemokake"))?;
            let ty = match type_ann {
                Some(t) => Some(self.type_ref(t, span)?),
                None => None,
            };
            Ok(Some(GlobalRef {
                c_name: self.g.globals[gid].c_name.clone(),
                mutable,
                type_ref: ty,
            }))
        } else {
            Ok(None)
        }
    }

    fn lookup_value(&self, name: &str, span: Span) -> Result<Option<ValueRef>> {
        if let Some(local) = self.lookup_local(name) {
            return Ok(Some(ValueRef::Local(local)));
        }
        let sym = self
            .g
            .program
            .lookup_symbol(self.module, name)
            .map_err(|d| self.conv_err(span, d))?;
        if let Some(sym) = sym {
            if let Some(global) = self.global_ref(sym)? {
                return Ok(Some(ValueRef::Global(global)));
            }
        }
        Ok(None)
    }

    fn has_value_name(&self, name: &str) -> Result<bool> {
        if self.lookup_local(name).is_some() {
            return Ok(true);
        }
        if let Some(sym) = self
            .g
            .program
            .lookup_symbol(self.module, name)
            .map_err(|d| self.conv_err(Span::new(1, 1), d))?
        {
            if self.global_ref(sym)?.is_some() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn module_symbol(
        &self,
        namespace: &str,
        name: &str,
        span: Span,
    ) -> Result<Option<Symbol>> {
        self.g
            .program
            .resolve_qualified(self.module, namespace, name)
            .map_err(|d| self.conv_err(span, d))
    }

    fn stmts(&mut self, stmts: &[Stmt]) -> Result<()> {
        for stmt in stmts {
            self.stmt(stmt)?;
        }
        Ok(())
    }

    fn block(&mut self, stmts: &[Stmt]) -> Result<()> {
        self.open();
        self.scopes.push(HashMap::new());
        let r = self.stmts(stmts);
        self.scopes.pop();
        self.close();
        r
    }

    fn debug_frame(&mut self, span: Span) {
        let file = self.g.program.modules[self.module]
            .path
            .to_string_lossy()
            .to_string();
        let function = self.debug_function.clone();
        let frame = self.temp();
        self.line("#ifdef AMBALANG_DEBUG".to_string());
        self.line(format!(
            "AmbaFrame {} __attribute__((cleanup(amba_frame_leave))) = {{0}};",
            frame
        ));
        self.line(format!(
            "amba_frame_enter(&{}, {}, {}, {});",
            frame,
            c_string(&function),
            c_string(&file),
            span.line
        ));
        self.line("#endif".to_string());
    }

    fn debug_hook(&mut self, span: Span) {
        let file = self.g.program.modules[self.module]
            .path
            .to_string_lossy()
            .to_string();
        let function = self.debug_function.clone();
        let mut seen: Vec<String> = Vec::new();
        let mut entries: Vec<String> = Vec::new();
        for scope in self.scopes.iter().rev() {
            let mut locals: Vec<_> = scope.iter().collect();
            locals.sort_by(|a, b| a.0.cmp(b.0));
            for (name, var) in locals {
                if name.starts_with("__") || seen.iter().any(|item| item == name) {
                    continue;
                }
                seen.push(name.clone());
                let ty = var
                    .type_ref
                    .as_ref()
                    .map(|item| item.display.clone())
                    .unwrap_or_else(|| "?".to_string());
                entries.push(format!(
                    "{{ {}, {}, &{} }}",
                    c_string(name),
                    c_string(&ty),
                    var.c_name
                ));
            }
        }
        let vars = if entries.is_empty() {
            "NULL".to_string()
        } else {
            format!("(AmbaDebugVar[]){{ {} }}", entries.join(", "))
        };
        self.line("#ifdef AMBALANG_DEBUG".to_string());
        self.line(format!(
            "amba_debug_stmt({}, {}, {}, {}, {});",
            c_string(&file),
            span.line,
            c_string(&function),
            vars,
            seen.len()
        ));
        self.line("#endif".to_string());
    }

    fn stmt(&mut self, stmt: &Stmt) -> Result<()> {
        self.debug_hook(stmt.span);
        match &stmt.kind {
            StmtKind::VarDecl {
                mutable,
                name,
                type_ann,
                init,
            } => self.var_decl(*mutable, name, type_ann.as_deref(), init.as_ref(), stmt.span),
            StmtKind::Destructure {
                mutable,
                init,
                targets,
            } => {
                let value = self.expr(init)?;
                let tmp = self.temp_value(&value);
                for (i, (key, name)) in targets.iter().enumerate() {
                    let slot = match key {
                        Some(key) => {
                            let id = self.g.intern(key);
                            let kv = self.temp_value(&format!("amba_teks_statis(&amba_s{})", id));
                            self.temp_value(&format!("amba_index_get({}, {})", tmp, kv))
                        }
                        None => self.temp_value(&format!(
                            "amba_index_get({}, amba_int({}))",
                            tmp, i
                        )),
                    };
                    self.declare_existing(name, slot, *mutable, None, stmt.span)?;
                }
                Ok(())
            }
            StmtKind::Block(body) => self.block(body),
            StmtKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                let c = self.expr(cond)?;
                self.line(format!("if (amba_truthy({})) {{", c));
                self.indent += 1;
                self.scopes.push(HashMap::new());
                self.stmts(then_branch)?;
                self.scopes.pop();
                self.indent -= 1;
                if let Some(else_branch) = else_branch {
                    self.line("} else {");
                    self.indent += 1;
                    self.stmt(else_branch)?;
                    self.indent -= 1;
                }
                self.line("}");
                Ok(())
            }
            StmtKind::While { cond, body } => self.while_loop(cond, body),
            StmtKind::ForEach {
                key,
                value,
                iterable,
                body,
            } => self.for_each(key.as_deref(), value, iterable, body, stmt.span),
            StmtKind::DoUntil { cond, body } => self.do_until(cond, body),
            StmtKind::Break => self.break_stmt(stmt.span),
            StmtKind::Continue => self.continue_stmt(stmt.span),
            StmtKind::BreakLabel(label) => self.jump_labeled(label, stmt.span, false),
            StmtKind::ContinueLabel(label) => self.jump_labeled(label, stmt.span, true),
            StmtKind::Labeled { label, body } => {
                let old = self.pending_label.replace(label.clone());
                let r = self.stmt(body);
                self.pending_label = old;
                r
            }
            StmtKind::Return(expr) => self.return_stmt(expr.as_ref(), stmt.span),
            StmtKind::Try {
                body,
                catch,
                finally,
            } => self.try_stmt(body, catch.as_ref(), finally.as_deref()),
            StmtKind::Throw(expr) => {
                let v = self.expr(expr)?;
                self.line(format!("amba_throw({});", v));
                Ok(())
            }
            StmtKind::Fatal(expr) => {
                let v = self.expr(expr)?;
                self.line(format!("amba_fatal({});", v));
                Ok(())
            }
            StmtKind::Match {
                value,
                arms,
                default,
            } => self.match_stmt(value, arms, default.as_deref()),
            StmtKind::Gas(expr) => {
                self.expr(expr)?;
                Ok(())
            }
            StmtKind::Exit(expr) => {
                if let Some(expr) = expr {
                    let v = self.expr(expr)?;
                    self.line(format!(
                        "fflush(NULL); exit((int)amba_integer({}, \"wis\"));",
                        v
                    ));
                } else {
                    self.line("fflush(NULL); exit(0);");
                }
                Ok(())
            }
            StmtKind::Baku(body) => self.block(body),
            StmtKind::Expr(expr) => {
                self.expr(expr)?;
                Ok(())
            }
        }
    }

    fn var_decl(
        &mut self,
        mutable: bool,
        name: &str,
        type_ann: Option<&str>,
        init: Option<&Expr>,
        span: Span,
    ) -> Result<()> {
        let ty = if let Some(ann) = type_ann {
            Some(self.type_ref(ann, span)?)
        } else {
            None
        };
        let value = if let Some(init) = init {
            self.expr(init)?
        } else if let Some(ty) = &ty {
            self.default_for_type(ty)
        } else {
            "amba_null()".to_string()
        };
        if let Some(ty) = &ty {
            self.emit_type_check(&value, ty, &format!("variabel '{}'", name))?;
        }
        let c_name = self.temp();
        self.line(format!(
            "{}AmbaValue {} = {};",
            self.declaration_prefix(),
            c_name,
            value
        ));
        self.declare_existing(name, c_name, mutable, ty, span)
    }

    fn compile_global_decl(&mut self, mid: usize, item_idx: usize) -> Result<()> {
        let gid = *self
            .g
            .global_by_item
            .get(&(mid, item_idx))
            .ok_or_else(|| self.err(Span::new(1, 1), "global ora ditemokake"))?;
        let info = &self.g.globals[gid];
        let c_name = info.c_name.clone();
        let type_ann = info.type_ann.clone();
        let span = info.span;
        let init = match &self
            .g
            .program
            .modules[mid]
            .ast
            .items[item_idx]
            .kind
        {
            ItemKind::Stmt(Stmt {
                kind: StmtKind::VarDecl { init, .. },
                ..
            }) => init.clone(),
            _ => None,
        };
        let ty = if let Some(ann) = &type_ann {
            Some(self.type_ref(ann, span)?)
        } else {
            None
        };
        let value = if let Some(init) = &init {
            self.expr(init)?
        } else if let Some(ty) = &ty {
            self.default_for_type(ty)
        } else {
            "amba_null()".to_string()
        };
        if let Some(ty) = &ty {
            self.emit_type_check(&value, ty, "variabel global")?;
        }
        self.line(format!("{} = {};", c_name, value));
        Ok(())
    }

    fn while_loop(&mut self, cond: &Expr, body: &[Stmt]) -> Result<()> {
        let cond_label = self.g.next_label();
        let cont_label = self.g.next_label();
        let break_label = self.g.next_label();
        self.line(format!("{}: ;", cond_label));
        let c = self.expr(cond)?;
        self.line(format!("if (!amba_truthy({})) goto {};", c, break_label));
        let label = self.pending_label.take();
        self.loop_stack
            .push((break_label.clone(), cont_label.clone(), label));
        self.scopes.push(HashMap::new());
        self.indent += 1;
        self.stmts(body)?;
        self.indent -= 1;
        self.scopes.pop();
        self.loop_stack.pop();
        self.line(format!("{}: ;", cont_label));
        self.line(format!("goto {};", cond_label));
        self.line(format!("{}: ;", break_label));
        Ok(())
    }

    fn for_each(
        &mut self,
        key: Option<&str>,
        value: &str,
        iterable: &Expr,
        body: &[Stmt],
        span: Span,
    ) -> Result<()> {
        let iterable = self.expr(iterable)?;
        let iterable = self.temp_value(&iterable);
        let len = self.g.next_temp();
        let index = self.g.next_temp();
        let cont_label = self.g.next_label();
        let break_label = self.g.next_label();
        self.line(format!(
            "long long {} = amba_iter_len({});",
            len, iterable
        ));
        self.line(format!(
            "for (long long {} = 0; {} < {}; {}++) {{",
            index, index, len, index
        ));
        self.indent += 1;
        self.scopes.push(HashMap::new());
        let label = self.pending_label.take();
        self.loop_stack
            .push((break_label.clone(), cont_label.clone(), label));
        if let Some(key) = key {
            let key_value = self.temp_value(&format!(
                "amba_iter_key({}, {})",
                iterable, index
            ));
            self.declare_existing(key, key_value, false, None, span)?;
            let value_value = self.temp_value(&format!(
                "amba_iter_pair({}, {})",
                iterable, index
            ));
            self.declare_existing(value, value_value, false, None, span)?;
        } else {
            let value_value = self.temp_value(&format!(
                "amba_iter_value({}, {})",
                iterable, index
            ));
            self.declare_existing(value, value_value, false, None, span)?;
        }
        self.stmts(body)?;
        self.loop_stack.pop();
        self.scopes.pop();
        self.line(format!("{}: ;", cont_label));
        self.indent -= 1;
        self.line("}");
        self.line(format!("{}: ;", break_label));
        Ok(())
    }

    fn do_until(&mut self, cond: &Expr, body: &[Stmt]) -> Result<()> {
        let body_label = self.g.next_label();
        let cont_label = self.g.next_label();
        let break_label = self.g.next_label();
        self.line(format!("{}: ;", body_label));
        let label = self.pending_label.take();
        self.loop_stack
            .push((break_label.clone(), cont_label.clone(), label));
        self.scopes.push(HashMap::new());
        self.indent += 1;
        self.stmts(body)?;
        self.indent -= 1;
        self.scopes.pop();
        self.loop_stack.pop();
        self.line(format!("{}: ;", cont_label));
        let c = self.expr(cond)?;
        self.line(format!("if (amba_truthy({})) goto {};", c, break_label));
        self.line(format!("goto {};", body_label));
        self.line(format!("{}: ;", break_label));
        Ok(())
    }

    fn break_stmt(&mut self, span: Span) -> Result<()> {
        if self.loop_stack.is_empty() {
            return Err(self.err(span, "'mandek' mung kena ing njero puteran"));
        }
        if self.in_finally && self.loop_stack.len() <= self.finally_loop_base {
            return Err(self.err(span, "'mandek' ora kena metu saka blok akhir"));
        }
        let target_depth = self.loop_stack.len();
        let target = self.loop_stack.last().unwrap().0.clone();
        self.flush_finalies(Some(target_depth))?;
        self.line(format!("goto {};", target));
        Ok(())
    }

    fn continue_stmt(&mut self, span: Span) -> Result<()> {
        if self.loop_stack.is_empty() {
            return Err(self.err(span, "'skip' mung kena ing njero puteran"));
        }
        if self.in_finally && self.loop_stack.len() <= self.finally_loop_base {
            return Err(self.err(span, "'skip' ora kena metu saka blok akhir"));
        }
        let target_depth = self.loop_stack.len();
        let target = self.loop_stack.last().unwrap().1.clone();
        self.flush_finalies(Some(target_depth))?;
        self.line(format!("goto {};", target));
        Ok(())
    }

    fn jump_labeled(&mut self, label: &str, span: Span, is_continue: bool) -> Result<()> {
        let pos = self
            .loop_stack
            .iter()
            .rposition(|(_, _, l)| l.as_deref() == Some(label))
            .ok_or_else(|| {
                self.err(span, format!("ora ana puteran kanthi label '{}'", label))
            })?;
        let target_depth = pos + 1;
        if self.in_finally && target_depth <= self.finally_loop_base {
            return Err(self.err(
                span,
                format!("'{}' ora kena metu saka blok akhir", label),
            ));
        }
        let target = if is_continue {
            self.loop_stack[pos].1.clone()
        } else {
            self.loop_stack[pos].0.clone()
        };
        self.flush_finalies(Some(target_depth))?;
        self.line(format!("goto {};", target));
        Ok(())
    }

    fn return_stmt(&mut self, expr: Option<&Expr>, span: Span) -> Result<()> {
        if self.in_finally {
            return Err(self.err(span, "'balek' ora kena ing blok akhir"));
        }
        if !self.allow_return {
            return Err(self.err(span, "'balek' mung kena ing njero fungsi"));
        }
        let value = if let Some(expr) = expr {
            self.expr(expr)?
        } else {
            "amba_null()".to_string()
        };
        if let Some(rt) = self.ret_type.clone() {
            self.emit_type_check(&value, &rt, "nilai bali")?;
        }
        let t = self.temp_value(&value);
        self.flush_finalies(None)?;
        self.line(format!("return {};", t));
        Ok(())
    }

    fn flush_finalies(&mut self, target_loop_depth: Option<usize>) -> Result<()> {
        let mut actions = Vec::new();
        for ctx in self.try_stack.iter().rev() {
            let exit = match target_loop_depth {
                None => true,
                Some(depth) => ctx.loop_depth >= depth,
            };
            if exit {
                actions.push((
                    ctx.finally.clone(),
                    ctx.scopes.clone(),
                    ctx.loop_depth,
                ));
            }
        }
        for (finally, scopes, loop_depth) in actions {
            self.line("amba_try_pop();");
            if let Some(finally) = finally {
                let saved_scopes = std::mem::replace(&mut self.scopes, scopes);
                let saved_in_finally = self.in_finally;
                let saved_base = self.finally_loop_base;
                self.in_finally = true;
                self.finally_loop_base = loop_depth;
                self.block(&finally)?;
                self.in_finally = saved_in_finally;
                self.finally_loop_base = saved_base;
                self.scopes = saved_scopes;
            }
        }
        Ok(())
    }

    fn try_stmt(
        &mut self,
        body: &[Stmt],
        catch: Option<&Catch>,
        finally: Option<&[Stmt]>,
    ) -> Result<()> {
        if catch.is_none() && finally.is_none() {
            return self.block(body);
        }
        let n = self.g.next_block();
        let snapshot = self.scopes.clone();
        let loop_depth = self.loop_stack.len();
        let finally_vec = finally.map(|f| f.to_vec());
        self.line("{");
        self.indent += 1;
        self.line(format!("AmbaTryState ts{};", n));
        self.line(format!("volatile int stage{} = 0;", n));
        self.line(format!("volatile AmbaValue caught{} = amba_null();", n));
        self.line(format!("int code{} = setjmp(ts{}.jb);", n, n));
        self.line(format!("if (code{} == 0) {{", n));
        self.indent += 1;
        self.line(format!("if (stage{} == 0) {{", n));
        self.indent += 1;
        self.line(format!("stage{} = 1;", n));
        self.line(format!("amba_try_push(&ts{});", n));
        self.try_stack.push(TryCtx {
            finally: finally_vec.clone(),
            scopes: snapshot.clone(),
            loop_depth,
        });
        self.block(body)?;
        self.try_stack.pop();
        self.line("amba_try_pop();");
        self.line(format!("stage{} = 3;", n));
        self.indent -= 1;
        self.line("}");
        self.indent -= 1;
        self.line("} else {");
        self.indent += 1;
        self.line(format!("if (stage{} == 1) {{", n));
        self.indent += 1;
        self.line("amba_try_pop();");
        if let Some(catch) = catch {
            self.line(format!("stage{} = 2;", n));
            self.line(format!("caught{} = amba_take_error();", n));
            self.line(format!("amba_try_push(&ts{});", n));
            self.try_stack.push(TryCtx {
                finally: finally_vec.clone(),
                scopes: snapshot.clone(),
                loop_depth,
            });
            self.open();
            self.scopes.push(HashMap::new());
            if let Some(binding) = &catch.binding {
                self.declare_existing(
                    binding,
                    format!("caught{}", n),
                    false,
                    None,
                    Span::new(1, 1),
                )?;
            }
            self.stmts(&catch.body)?;
            self.scopes.pop();
            self.close();
            self.try_stack.pop();
            self.line("amba_try_pop();");
            self.line(format!("stage{} = 3;", n));
        } else {
            self.line(format!("stage{} = 4;", n));
        }
        self.indent -= 1;
        self.line(format!("}} else if (stage{} == 2) {{", n));
        self.indent += 1;
        self.line("amba_try_pop();");
        self.line(format!("stage{} = 4;", n));
        self.indent -= 1;
        self.line("} else {");
        self.indent += 1;
        self.line(format!("stage{} = 4;", n));
        self.indent -= 1;
        self.line("}");
        self.indent -= 1;
        self.line("}");
        if let Some(finally) = finally {
            let saved_scopes = std::mem::replace(&mut self.scopes, snapshot);
            let saved_in_finally = self.in_finally;
            let saved_base = self.finally_loop_base;
            self.in_finally = true;
            self.finally_loop_base = loop_depth;
            self.block(finally)?;
            self.in_finally = saved_in_finally;
            self.finally_loop_base = saved_base;
            self.scopes = saved_scopes;
        }
        self.line(format!("if (stage{} == 4) {{", n));
        self.indent += 1;
        self.line("amba_rethrow();");
        self.indent -= 1;
        self.line("}");
        self.indent -= 1;
        self.line("}");
        Ok(())
    }

    fn match_stmt(
        &mut self,
        value: &Expr,
        arms: &[MatchArm],
        default: Option<&[Stmt]>,
    ) -> Result<()> {
        let v = self.expr(value)?;
        let v = self.temp_value(&v);
        let end = self.g.next_label();
        for arm in arms {
            let mut groups = Vec::new();
            let mut binds = Vec::new();
            for pat in &arm.patterns {
                let emitted = self.pattern_emit(pat, &v)?;
                let cond = if emitted.conds.is_empty() {
                    "1".to_string()
                } else {
                    emitted.conds.join(" && ")
                };
                groups.push(cond);
                binds.extend(emitted.binds);
            }
            self.line(format!("if ({}) {{", groups.join(" || ")));
            self.indent += 1;
            self.scopes.push(HashMap::new());
            for (name, expr) in binds {
                let t = self.temp_value(&expr);
                self.declare_existing(&name, t, false, None, value.span)?;
            }
            if let Some(guard) = &arm.guard {
                let g = self.expr(guard)?;
                self.line(format!("if (amba_truthy({})) {{", g));
                self.indent += 1;
                self.stmts(&arm.body)?;
                self.line(format!("goto {};", end));
                self.indent -= 1;
                self.line("}");
            } else {
                self.stmts(&arm.body)?;
                self.line(format!("goto {};", end));
            }
            self.scopes.pop();
            self.indent -= 1;
            self.line("}");
        }
        if let Some(default) = default {
            self.scopes.push(HashMap::new());
            self.stmts(default)?;
            self.scopes.pop();
        }
        self.line(format!("{}: ;", end));
        Ok(())
    }

    fn pattern_emit(&mut self, pat: &Pattern, value: &str) -> Result<PatternEmit> {
        let mut out = PatternEmit {
            conds: Vec::new(),
            binds: Vec::new(),
        };
        match pat {
            Pattern::Wildcard => {}
            Pattern::Bind(name) => out.binds.push((name.clone(), value.to_string())),
            Pattern::Array(items) => {
                out.conds
                    .push(format!("amba_pattern_array({}, {})", value, items.len()));
                for (i, item) in items.iter().enumerate() {
                    let sub = format!("amba_index_get({}, amba_int({}))", value, i);
                    let emitted = self.pattern_emit(item, &sub)?;
                    out.conds.extend(emitted.conds);
                    out.binds.extend(emitted.binds);
                }
            }
            Pattern::Object(entries) => {
                for (key, item) in entries {
                    let lit = c_bytes_literal(key.as_bytes());
                    let len = key.as_bytes().len();
                    out.conds.push(format!(
                        "amba_pattern_has({}, {}, {})",
                        value, lit, len
                    ));
                    let sub = format!("amba_pattern_get({}, {}, {})", value, lit, len);
                    let emitted = self.pattern_emit(item, &sub)?;
                    out.conds.extend(emitted.conds);
                    out.binds.extend(emitted.binds);
                }
            }
            _ => {
                let lit = self.pattern_value(pat)?;
                out.conds.push(format!("amba_equal({}, {})", value, lit));
            }
        }
        Ok(out)
    }

    fn pattern_value(&mut self, pat: &Pattern) -> Result<String> {
        Ok(match pat {
            Pattern::Null => "amba_null()".to_string(),
            Pattern::Bool(b) => format!("amba_logika({})", if *b { 1 } else { 0 }),
            Pattern::Int(n) => format!("amba_int({})", n),
            Pattern::Float(f) => format!("amba_des({:?})", f),
            Pattern::Text(s) => {
                let id = self.g.intern(s);
                format!("amba_teks_statis(&amba_s{})", id)
            }
            Pattern::Wildcard => "1".to_string(),
            Pattern::Enum { enum_name, variant } => {
                let sym = self
                    .g
                    .program
                    .lookup_symbol(self.module, enum_name)
                    .map_err(|d| self.conv_err(Span::new(1, 1), d))?;
                let Some(Symbol::Enum { module, item }) = sym else {
                    return Err(self.err(
                        Span::new(1, 1),
                        format!("'{}' dudu pilihan", enum_name),
                    ));
                };
                let id = self
                    .g
                    .variant_id(EnumKey { module, item }, variant)
                    .ok_or_else(|| {
                        self.err(
                            Span::new(1, 1),
                            format!("pilihan '{}' ora duwe varian '{}'", enum_name, variant),
                        )
                    })?;
                format!("amba_int({})", id)
            }
            Pattern::Bind(_) | Pattern::Array(_) | Pattern::Object(_) => {
                unreachable!("pola non-literal ora duwe nilai literal")
            }
        })
    }

    fn expr(&mut self, expr: &Expr) -> Result<String> {
        let span = expr.span;
        match &expr.kind {
            ExprKind::Null => Ok("amba_null()".to_string()),
            ExprKind::Bool(b) => Ok(format!("amba_logika({})", if *b { 1 } else { 0 })),
            ExprKind::Int(n) => Ok(format!("amba_int({})", n)),
            ExprKind::Float(f) => Ok(format!("amba_des({:?})", f)),
            ExprKind::Text(s) => {
                let id = self.g.intern(s);
                Ok(format!("amba_teks_statis(&amba_s{})", id))
            }
            ExprKind::Ident(name) => self.ident_value(name, span),
            ExprKind::This => {
                if self.self_class.is_none() {
                    Err(self.err(span, "'iki' mung kena ing njero metode"))
                } else {
                    Ok("self".to_string())
                }
            }
            ExprKind::ListComp {
                element,
                key,
                value,
                iterable,
                guard,
            } => {
                let acc = self.temp();
                let hidden = format!("__comp_{}", acc);
                let mark = self.buf.len();
                self.comp_scope(|this| {
                    this.line(format!("AmbaValue {} = amba_new_array();", acc));
                    this.declare_existing(&hidden, acc.clone(), true, None, span)?;
                    let body = guard_stmt(guard, dorong_stmt(&hidden, element, span), span);
                    this.for_each(key.as_deref(), value, iterable, &[body], span)
                })?;
                let captured = self.buf.split_off(mark);
                Ok(format!("({{ {} {}; }})", captured, acc))
            }
            ExprKind::ObjectComp {
                key,
                value,
                key_var,
                value_var,
                iterable,
                guard,
            } => {
                let acc = self.temp();
                let hidden = format!("__comp_obj_{}", acc);
                let mark = self.buf.len();
                self.comp_scope(|this| {
                    this.line(format!("AmbaValue {} = amba_new_object();", acc));
                    this.declare_existing(&hidden, acc.clone(), true, None, span)?;
                    let obj = Expr {
                        kind: ExprKind::Ident(hidden.clone()),
                        span,
                    };
                    let target = Expr {
                        kind: ExprKind::Index {
                            object: Box::new(obj),
                            index: key.clone(),
                        },
                        span,
                    };
                    let assign = Expr {
                        kind: ExprKind::Assign {
                            op: AssignOp::Assign,
                            target: Box::new(target),
                            value: value.clone(),
                        },
                        span,
                    };
                    let body = guard_stmt(guard, expr_stmt(assign, span), span);
                    this.for_each(
                        Some(key_var.as_str()),
                        value_var.as_str(),
                        iterable,
                        &[body],
                        span,
                    )
                })?;
                let captured = self.buf.split_off(mark);
                Ok(format!("({{ {} {}; }})", captured, acc))
            }
            ExprKind::Array(items) => {
                let arr = self.temp_value("amba_new_array()");
                for item in items {
                    let v = self.expr(item)?;
                    self.line(format!("amba_push({}, {});", arr, v));
                }
                Ok(arr)
            }
            ExprKind::Object(entries) => {
                let obj = self.temp_value("amba_new_object()");
                for (key, value) in entries {
                    let v = self.expr(value)?;
                    self.line(format!(
                        "amba_object_set({}, {}, {}, {});",
                        obj,
                        c_bytes_literal(key.as_bytes()),
                        key.as_bytes().len(),
                        v
                    ));
                }
                Ok(obj)
            }
            ExprKind::Unary { op, expr } => {
                let v = self.expr(expr)?;
                let call = match op {
                    UnOp::Neg => format!("amba_op_neg({})", v),
                    UnOp::Pos => v,
                    UnOp::Not => format!("amba_op_not({})", v),
                    UnOp::BitNot => format!("amba_op_bitnot({})", v),
                };
                Ok(self.temp_value(&call))
            }
            ExprKind::Ternary {
                cond,
                then_expr,
                else_expr,
            } => {
                let c = self.expr(cond)?;
                let t = self.expr(then_expr)?;
                let e = self.expr(else_expr)?;
                Ok(format!("(amba_truthy({}) ? {} : {})", c, t, e))
            }
            ExprKind::Binary { op, left, right } => {
                let l = self.expr(left)?;
                let r = self.expr(right)?;
                let call = match op {
                    BinOp::Add => format!("amba_op_add({}, {})", l, r),
                    BinOp::Sub => format!("amba_op_sub({}, {})", l, r),
                    BinOp::Mul => format!("amba_op_mul({}, {})", l, r),
                    BinOp::Div => format!("amba_op_div({}, {})", l, r),
                    BinOp::Mod => format!("amba_op_mod({}, {})", l, r),
                    BinOp::Pow => format!("amba_op_pow({}, {})", l, r),
                    BinOp::Eq => format!("amba_op_eq({}, {})", l, r),
                    BinOp::Ne => format!("amba_op_ne({}, {})", l, r),
                    BinOp::Lt => format!("amba_op_lt({}, {})", l, r),
                    BinOp::Le => format!("amba_op_le({}, {})", l, r),
                    BinOp::Gt => format!("amba_op_gt({}, {})", l, r),
                    BinOp::Ge => format!("amba_op_ge({}, {})", l, r),
                    BinOp::BitAnd => format!("amba_op_band({}, {})", l, r),
                    BinOp::BitOr => format!("amba_op_bor({}, {})", l, r),
                    BinOp::BitXor => format!("amba_op_bxor({}, {})", l, r),
                    BinOp::Shl => format!("amba_op_shl({}, {})", l, r),
                    BinOp::Shr => format!("amba_op_shr({}, {})", l, r),
                    BinOp::In => format!("amba_contains({}, {})", r, l),
                };
                Ok(self.temp_value(&call))
            }
            ExprKind::Logical { op, left, right } => {
                let l = self.expr(left)?;
                let t = self.temp_value(&l);
                self.line(format!("if (amba_truthy({})) {{", t));
                self.indent += 1;
                match op {
                    LogicalOp::And => {
                        let r = self.expr(right)?;
                        self.line(format!("{} = amba_logika(amba_truthy({}));", t, r));
                    }
                    LogicalOp::Or => {
                        self.line(format!("{} = amba_logika(1);", t));
                    }
                }
                self.indent -= 1;
                self.line("} else {");
                self.indent += 1;
                match op {
                    LogicalOp::And => {
                        self.line(format!("{} = amba_logika(0);", t));
                    }
                    LogicalOp::Or => {
                        let r = self.expr(right)?;
                        self.line(format!("{} = amba_logika(amba_truthy({}));", t, r));
                    }
                }
                self.indent -= 1;
                self.line("}");
                Ok(t)
            }
            ExprKind::Assign { op, target, value } => self.assign(op, target, value, span),
            ExprKind::Call { callee, args, named } => {
                if !named.is_empty() {
                    return self.call_named(callee, args, named, span);
                }
                self.call(callee, args, span)
            }
            ExprKind::Index { object, index } => {
                let o = self.expr(object)?;
                let i = self.expr(index)?;
                Ok(self.temp_value(&format!("amba_index_get({}, {})", o, i)))
            }
            ExprKind::Slice {
                object,
                start,
                end,
                inclusive,
            } => {
                let object = self.expr(object)?;
                let start = match start {
                    Some(start) => self.expr(start)?,
                    None => "amba_null()".to_string(),
                };
                let end = match end {
                    Some(end) => self.expr(end)?,
                    None => "amba_null()".to_string(),
                };
                Ok(self.temp_value(&format!(
                    "amba_slice({}, {}, {}, {})",
                    object,
                    start,
                    end,
                    if *inclusive { 1 } else { 0 }
                )))
            }
            ExprKind::Range {
                start,
                end,
                inclusive,
            } => {
                let start = self.expr(start)?;
                let end = self.expr(end)?;
                Ok(self.temp_value(&format!(
                    "amba_range({}, {}, {})",
                    start,
                    end,
                    if *inclusive { 1 } else { 0 }
                )))
            }
            ExprKind::Field { object, field } => self.field_value(object, field, span),
            ExprKind::New { class, args } => self.new_expr(class, args, span),
            ExprKind::SuperCall { args } => self.super_call(args, span),
            ExprKind::SuperMethod { name, args } => self.super_method(name, args, span),
            ExprKind::Cast {
                expr,
                target,
                checked,
            } => {
                let v = self.expr(expr)?;
                let ty = self.type_ref(target, span)?;
                match ty.resolved {
                    ResolvedType::Builtin(_) => Ok(self.temp_value(&format!(
                        "amba_cast({}, {}, NULL, {})",
                        v,
                        c_string(&ty.display),
                        if *checked { 1 } else { 0 }
                    ))),
                    ResolvedType::Class(key) => {
                        let cid = *self
                            .g
                            .class_by_key
                            .get(&key)
                            .ok_or_else(|| self.err(span, "kelas ora ditemokake"))?;
                        Ok(self.temp_value(&format!(
                            "amba_cast({}, {}, &{}, {})",
                            v,
                            c_string(&ty.display),
                            self.g.class_c_name(cid),
                            if *checked { 1 } else { 0 }
                        )))
                    }
                    ResolvedType::Enum(key) => {
                        let info = self
                            .g
                            .enum_info(key)
                            .ok_or_else(|| self.err(span, "pilihan ora ditemokake"))?;
                        let name = info.name.clone();
                        let c_name = info.c_name.clone();
                        let count = info.variants.len();
                        let t = self.temp_value(&v);
                        self.line(format!(
                            "amba_check_enum({}, {}, {}_values, {}, {});",
                            t,
                            c_string(&name),
                            c_name,
                            count,
                            c_string("cast")
                        ));
                        Ok(t)
                    }
                }
            }
            ExprKind::Cangkeman(body) => {
                let result_array = self.temp_value("amba_new_array()");
                if body.len() == 1 {
                    let branch = &body[0];
                    let lambda = Expr {
                        kind: ExprKind::Lambda {
                            params: Vec::new(),
                            ret_type: None,
                            body: vec![branch.clone()],
                        },
                        span: branch.span,
                    };
                    let value = self.expr(&lambda)?;
                    let result = self.temp_value(&format!("amba_panggil_fungsi({}, 0, NULL)", value));
                    self.line(format!("amba_push({}, {});", result_array, result));
                } else if !body.is_empty() {
                    let mut branches = Vec::new();
                    for branch in body {
                        let lambda = Expr {
                            kind: ExprKind::Lambda {
                                params: Vec::new(),
                                ret_type: None,
                                body: vec![branch.clone()],
                            },
                            span: branch.span,
                        };
                        let value = self.expr(&lambda)?;
                        let slot = self.temp();
                        self.line(format!("AmbaParallel {};", slot));
                        self.line(format!("amba_parallel_start(&{}, {});", slot, value));
                        branches.push(slot);
                    }
                    for slot in &branches {
                        self.line(format!("amba_parallel_join(&{});", slot));
                        let result = self.temp_value(&format!("amba_parallel_result(&{})", slot));
                        self.line(format!("amba_push({}, {});", result_array, result));
                    }
                    self.line("amba_parallel_finish();".to_string());
                }
                Ok(result_array)
            }
            ExprKind::Lambda {
                params,
                ret_type,
                body,
            } => {
                for p in params {
                    if p.default.is_some() || p.variadic {
                        return Err(self.err(
                            p.span,
                            "lambda durung ndhukung param gawan utawa variadic",
                        ));
                    }
                }
                // Kabeh variabel lokal sing katon dijupuk kanthi nilai.
                // HashMap ora urut, mula urutake jeneng supaya output stabil.
                let mut captures: Vec<(String, String, bool)> = Vec::new();
                for scope in &self.scopes {
                    for (name, var) in scope {
                        if name.starts_with("__") {
                            continue;
                        }
                        if let Some(slot) =
                            captures.iter_mut().find(|(n, _, _)| n == name)
                        {
                            *slot = (name.clone(), var.c_name.clone(), var.mutable);
                        } else {
                            captures.push((name.clone(), var.c_name.clone(), var.mutable));
                        }
                    }
                }
                captures.sort_by(|a, b| a.0.cmp(&b.0));
                let nilai_env: Vec<String> =
                    captures.iter().map(|(_, c, _)| c.clone()).collect();
                let env = if nilai_env.is_empty() {
                    "NULL".to_string()
                } else {
                    format!("(AmbaValue[]){{{}}}", nilai_env.join(", "))
                };
                let capture_info: Vec<(String, bool)> =
                    captures.iter().map(|(n, _, m)| (n.clone(), *m)).collect();
                let jumlah = capture_info.len();

                let id = self.g.lambdas.len();
                let c_name = format!("amba_lam{}", id);
                self.g.lambdas.push(LambdaInfo {
                    c_name: c_name.clone(),
                    module: self.module,
                    params: params.clone(),
                    ret_type: ret_type.clone(),
                    body: body.clone(),
                    captures: capture_info,
                    span,
                });
                Ok(format!("amba_fungsi({}, {}, {})", c_name, env, jumlah))
            }
            ExprKind::TypeOf(inner) => {
                let v = self.expr(inner)?;
                Ok(self.temp_value(&format!("amba_type_of({})", v)))
            }
            ExprKind::Await(inner) => {
                let v = self.expr(inner)?;
                Ok(self.temp_value(&format!("amba_await({})", v)))
            }
            ExprKind::Promise(inner) => {
                let v = self.expr(inner)?;
                Ok(self.temp_value(&format!("amba_promise_resolved({})", v)))
            }
            ExprKind::Address(inner) => {
                let p = self.lvalue_pointer(inner)?;
                Ok(self.temp_value(&format!("amba_pointer_cell({}, 1)", p)))
            }
            ExprKind::Deref(inner) => {
                let v = self.expr(inner)?;
                Ok(self.temp_value(&format!("amba_deref({})", v)))
            }
            ExprKind::Borrow { mutable, expr } => {
                let p = self.lvalue_pointer(expr)?;
                Ok(self.temp_value(&format!(
                    "amba_pointer_cell({}, {})",
                    p,
                    if *mutable { 1 } else { 0 }
                )))
            }
        }
    }

    fn ident_value(&mut self, name: &str, span: Span) -> Result<String> {
        match self.lookup_value(name, span)? {
            Some(ValueRef::Local(v)) => Ok(v.c_name),
            Some(ValueRef::Global(v)) => Ok(v.c_name),
            None => {
                if self.g.program.is_import_alias(self.module, name) {
                    return Err(self.err(
                        span,
                        format!("'{}' iku paket; gunakake {}.jeneng", name, name),
                    ));
                }
                Err(self.err(span, format!("variabel '{}' ora ditemokake", name)))
            }
        }
    }

    fn field_value(&mut self, object: &Expr, field: &str, span: Span) -> Result<String> {
        if let ExprKind::Ident(ns) = &object.kind {
            if !self.has_value_name(ns)? {
                if let Some(Symbol::Enum { module, item }) = self
                    .g
                    .program
                    .lookup_symbol(self.module, ns)
                    .map_err(|d| self.conv_err(span, d))?
                {
                    let key = EnumKey { module, item };
                    let id = self.g.variant_id(key, field).ok_or_else(|| {
                        self.err(
                            span,
                            format!("pilihan '{}' ora duwe varian '{}'", ns, field),
                        )
                    })?;
                    return Ok(format!("amba_int({})", id));
                }
                if let Some(sym) = self.module_symbol(ns, field, span)? {
                    return match sym {
                        Symbol::Global { .. } => {
                            let gref = self
                                .global_ref(sym)?
                                .ok_or_else(|| self.err(span, "global ora ditemokake"))?;
                            Ok(gref.c_name)
                        }
                        _ => Err(self.err(
                            span,
                            format!("'{}.{}' dudu nilai", ns, field),
                        )),
                    };
                }
            }
        }
        let obj = self.expr(object)?;
        let caller = self.caller_expr();
        Ok(self.temp_value(&format!(
            "amba_field_get({}, {}, {})",
            obj,
            c_string(field),
            caller
        )))
    }

    fn new_expr(&mut self, class: &str, args: &[Expr], span: Span) -> Result<String> {
        let ty = self.type_ref(class, span)?;
        let key = match ty.resolved {
            ResolvedType::Class(key) => key,
            ResolvedType::Builtin(_) | ResolvedType::Enum(_) => {
                return Err(self.err(span, format!("'{}' dudu golongan", class)));
            }
        };
        let cid = *self
            .g
            .class_by_key
            .get(&key)
            .ok_or_else(|| self.err(span, "golongan ora ditemokake"))?;
        let mut argv = Vec::new();
        for arg in args {
            argv.push(self.expr(arg)?);
        }
        let argc = argv.len();
        let arr = self.args_array(&argv);
        let inst = self.temp_value(&format!(
            "amba_new_instance(&{})",
            self.g.class_c_name(cid)
        ));
        self.line(format!("{}({});", self.g.class_init_name(cid), inst));
        self.line(format!(
            "amba_construct({}, {}, {}, {});",
            inst,
            argc,
            arr,
            self.caller_expr()
        ));
        Ok(inst)
    }

    fn super_call(&mut self, args: &[Expr], span: Span) -> Result<String> {
        let Some(cid) = self.self_class else {
            return Err(self.err(span, "turunan() mung kena ing njero metode"));
        };
        if !self.is_constructor {
            return Err(self.err(span, "turunan(...) mung kena ing konstruktor"));
        }
        let Some(parent) = self.g.classes[cid].parent else {
            return Err(self.err(span, "kelas iki ora duwe kelas induk"));
        };
        let mut argv = Vec::new();
        for arg in args {
            argv.push(self.expr(arg)?);
        }
        let argc = argv.len();
        let arr = self.args_array(&argv);
        let self_expr = "self".to_string();
        let parent_name = self.g.class_c_name(parent).to_string();
        let caller = self.caller_expr();
        Ok(self.temp_value(&format!(
            "amba_construct_from({}, &{}, {}, {}, {})",
            self_expr, parent_name, argc, arr, caller
        )))
    }

    fn super_method(&mut self, name: &str, args: &[Expr], span: Span) -> Result<String> {
        let Some(cid) = self.self_class else {
            return Err(self.err(span, "turunan.metode() mung kena ing njero metode"));
        };
        let Some(parent) = self.g.classes[cid].parent else {
            return Err(self.err(span, "kelas iki ora duwe kelas induk"));
        };
        let mut argv = Vec::new();
        for arg in args {
            argv.push(self.expr(arg)?);
        }
        let argc = argv.len();
        let arr = self.args_array(&argv);
        let parent_name = self.g.class_c_name(parent).to_string();
        let caller = self.caller_expr();
        Ok(self.temp_value(&format!(
            "amba_method_call_from(self, &{}, {}, {}, {}, {})",
            parent_name,
            c_string(name),
            argc,
            arr,
            caller
        )))
    }

    fn args_array(&mut self, argv: &[String]) -> String {
        if argv.is_empty() {
            return "NULL".to_string();
        }
        let name = format!("a{}", self.g.next_temp());
        self.line(format!("AmbaValue {}[{}];", name, argv.len()));
        for (i, arg) in argv.iter().enumerate() {
            self.line(format!("{}[{}] = {};", name, i, arg));
        }
        name
    }

    fn call_named(
        &mut self,
        callee: &Expr,
        args: &[Expr],
        named: &[NamedArg],
        span: Span,
    ) -> Result<String> {
        match &callee.kind {
            ExprKind::Ident(name) => {
                if self.lookup_local(name).is_none() {
                    let sym = self
                        .g
                        .program
                        .lookup_symbol(self.module, name)
                        .map_err(|d| self.conv_err(span, d))?;
                    if let Some(sym @ Symbol::Function { .. }) = sym {
                        let func = self
                            .g
                            .program
                            .function(sym)
                            .ok_or_else(|| self.err(span, "fungsi ora ditemokake"))?
                            .clone();
                        let reordered =
                            crate::program::bind_named_args(&func.params, args, named)
                                .map_err(|m| self.err(span, m))?;
                        return self.direct_call(sym, &reordered, span);
                    }
                }
                if lang::is_builtin_function(name) {
                    return Err(self.err(
                        span,
                        format!("fungsi bawaan '{}' ora ndhukung argumen jeneng", name),
                    ));
                }
                Err(self.err(span, format!("fungsi '{}' ora ditemokake", name)))
            }
            ExprKind::Field { object, field } => {
                if let ExprKind::Ident(ns) = &object.kind {
                    if !self.has_value_name(ns)? {
                        if let Some(sym @ Symbol::Function { .. }) =
                            self.module_symbol(ns, field, span)?
                        {
                            let func = self
                                .g
                                .program
                                .function(sym)
                                .ok_or_else(|| self.err(span, "fungsi ora ditemokake"))?
                                .clone();
                            let reordered =
                                crate::program::bind_named_args(&func.params, args, named)
                                    .map_err(|m| self.err(span, m))?;
                            return self.direct_call(sym, &reordered, span);
                        }
                    }
                }
                let obj = self.expr(object)?;
                let mut argv = Vec::new();
                for arg in args {
                    argv.push(self.expr(arg)?);
                }
                let argc = argv.len();
                let arr = self.args_array(&argv);
                let kwargs = self.temp_value("amba_new_object()");
                for n in named {
                    let v = self.expr(&n.value)?;
                    self.line(format!(
                        "amba_object_set({}, {}, {}, {});",
                        kwargs,
                        c_bytes_literal(n.name.as_bytes()),
                        n.name.as_bytes().len(),
                        v
                    ));
                }
                Ok(self.temp_value(&format!(
                    "amba_method_call_kw({}, {}, {}, {}, {}, {})",
                    obj,
                    c_string(field),
                    argc,
                    arr,
                    kwargs,
                    self.caller_expr()
                )))
            }
            _ => Err(self.err(span, "ekspresi iki ora bisa dipanggil")),
        }
    }

    fn call(&mut self, callee: &Expr, args: &[Expr], span: Span) -> Result<String> {
        match &callee.kind {
            ExprKind::Ident(name) => {
                if let Some(value) = self.lookup_value(name, span)? {
                    let c_name = match value {
                        ValueRef::Local(v) => v.c_name,
                        ValueRef::Global(g) => g.c_name,
                    };
                    let mut argv = Vec::new();
                    for arg in args {
                        argv.push(self.expr(arg)?);
                    }
                    let argc = argv.len();
                    let arr = self.args_array(&argv);
                    return Ok(self.temp_value(&format!(
                        "amba_panggil_fungsi({}, {}, {})",
                        c_name, argc, arr
                    )));
                }
                let sym = self
                    .g
                    .program
                    .lookup_symbol(self.module, name)
                    .map_err(|d| self.conv_err(span, d))?;
                if let Some(sym) = sym {
                    return match sym {
                        Symbol::Function { .. } => self.direct_call(sym, args, span),
                        _ => Err(self.err(span, format!("'{}' dudu fungsi", name))),
                    };
                }
                if self.g.program.is_import_alias(self.module, name) {
                    return Err(self.err(
                        span,
                        format!("'{}' iku paket; gunakake {}.jeneng", name, name),
                    ));
                }
                if lang::is_builtin_function(name) {
                    if let Some(result) = self.builtin_call(name, args, span)? {
                        return Ok(result);
                    }
                }
                Err(self.err(span, format!("fungsi '{}' ora ditemokake", name)))
            }
            ExprKind::Field { object, field } => {
                if let ExprKind::Ident(ns) = &object.kind {
                    if !self.has_value_name(ns)? {
                        if let Some(sym) = self.module_symbol(ns, field, span)? {
                            return match sym {
                                Symbol::Function { .. } => self.direct_call(sym, args, span),
                                _ => Err(self.err(
                                    span,
                                    format!("'{}.{}' dudu fungsi", ns, field),
                                )),
                            };
                        }
                    }
                }
                let obj = self.expr(object)?;
                let mut argv = Vec::new();
                for arg in args {
                    argv.push(self.expr(arg)?);
                }
                let argc = argv.len();
                let arr = self.args_array(&argv);
                Ok(self.temp_value(&format!(
                    "amba_method_call({}, {}, {}, {}, {})",
                    obj,
                    c_string(field),
                    argc,
                    arr,
                    self.caller_expr()
                )))
            }
            _ => {
                let f = self.expr(callee)?;
                let mut argv = Vec::new();
                for arg in args {
                    argv.push(self.expr(arg)?);
                }
                let argc = argv.len();
                let arr = self.args_array(&argv);
                Ok(self.temp_value(&format!(
                    "amba_panggil_fungsi({}, {}, {})",
                    f, argc, arr
                )))
            }
        }
    }

    fn direct_call(&mut self, sym: Symbol, args: &[Expr], span: Span) -> Result<String> {
        let func = self
            .g
            .program
            .function(sym)
            .ok_or_else(|| self.err(span, "fungsi ora ditemokake"))?
            .clone();
        let (min_arity, max_arity) = arity_bounds(&func.params);
        if args.len() < min_arity
            || (max_arity >= 0 && args.len() > max_arity as usize)
        {
            let need = if max_arity < 0 {
                format!("paling sethithik {}", min_arity)
            } else if min_arity == max_arity as usize {
                min_arity.to_string()
            } else {
                format!("{}..{}", min_arity, max_arity)
            };
            return Err(self.err(
                span,
                format!(
                    "fungsi '{}' butuh {} argumen, diwenehi {}",
                    func.name,
                    need,
                    args.len()
                ),
            ));
        }
        let fid = *self
            .g
            .func_by_item
            .get(&(sym.module(), sym.item()))
            .ok_or_else(|| self.err(span, "fungsi ora ditemokake"))?;
        let c_name = self.g.functions[fid].c_name.clone();
        let mut argv = Vec::new();
        for arg in args {
            argv.push(self.expr(arg)?);
        }
        let argc = argv.len();
        let arr = self.args_array(&argv);
        Ok(self.temp_value(&format!("{}({}, {})", c_name, argc, arr)))
    }

    fn builtin_call(
        &mut self,
        name: &str,
        args: &[Expr],
        span: Span,
    ) -> Result<Option<String>> {
        if !lang::is_builtin_function(name) {
            return Ok(None);
        }
        let mut argv = Vec::new();
        for arg in args {
            argv.push(self.expr(arg)?);
        }
        let argc = argv.len();
        let arity = |n: usize| -> Result<()> {
            if argc != n {
                Err(self.err(
                    span,
                    format!("{}() butuh {} argumen, diwenehi {}", name, n, argc),
                ))
            } else {
                Ok(())
            }
        };
        let call0 = match name {
            "argumen" => Some("amba_env_argumen"),
            "direktori_kerja" => Some("amba_env_direktori_kerja"),
            "wektu" => Some("amba_sys_wektu"),
            "wektu_mili" => Some("amba_sys_wektu_mili"),
            "acak" => Some("amba_sys_acak"),
            _ => None,
        };
        if let Some(f) = call0 {
            arity(0)?;
            return Ok(Some(self.temp_value(&format!("{}()", f))));
        }

        let call1 = match name {
            "gedhe" => Some("amba_text_gedhe"),
            "cilik" => Some("amba_text_cilik"),
            "trim" => Some("amba_text_trim"),
            "angka_dari" => Some("amba_text_angka_dari"),
            "desimal_dari" => Some("amba_text_desimal_dari"),
            "kode_karakter" => Some("amba_text_kode_karakter"),
            "karakter_dari" => Some("amba_text_karakter_dari"),
            "byte_dari" => Some("amba_text_byte_dari"),
            "akar" => Some("amba_num_akar"),
            "mutlak" => Some("amba_num_mutlak"),
            "lantai" => Some("amba_num_lantai"),
            "langit" => Some("amba_num_langit"),
            "bulat" => Some("amba_num_bulat"),
            "sin" => Some("amba_num_sin"),
            "cos" => Some("amba_num_cos"),
            "tan" => Some("amba_num_tan"),
            "log" => Some("amba_num_log"),
            "exp" => Some("amba_num_exp"),
            "urut" => Some("amba_coll_urut"),
            "balik" => Some("amba_coll_balik"),
            "waca_berkas" => Some("amba_file_waca"),
            "ana_berkas" => Some("amba_file_ana"),
            "busak_berkas" => Some("amba_file_busak"),
            "env" => Some("amba_env_jupuk"),
            "ganti_direktori" => Some("amba_env_ganti_direktori"),
            "jalankan" => Some("amba_sys_jalankan"),
            "jalankan_output" => Some("amba_sys_jalankan_output"),
            "py_impor" => Some("amba_py_impor"),
            "py_eval" => Some("amba_py_eval"),
            "py_eksekusi" => Some("amba_py_eksekusi"),
            "py_nilai" => Some("amba_py_nilai"),
            "py_teks" => Some("amba_py_teks"),
            "py_jenis" => Some("amba_py_jenis"),
            "py_lepas" => Some("amba_py_lepas"),
            "py_ukur" => Some("amba_py_ukur"),
            "py_repr" => Some("amba_py_repr"),
            "py_dir" => Some("amba_py_dir"),
            _ => None,
        };
        if name == "celeng" {
            match argc {
                1 => return Ok(Some(self.temp_value(&format!("amba_force_unwrap({})", argv[0])))),
                2 => {
                    return Ok(Some(self.temp_value(&format!(
                        "amba_force_unwrap_or({}, {})",
                        argv[0], argv[1]
                    ))))
                }
                _ => {
                    return Err(self.err(
                        span,
                        format!("celeng() butuh 1 utawa 2 argumen, diwenehi {}", argc),
                    ))
                }
            }
        }

        if let Some(f) = call1 {
            arity(1)?;
            return Ok(Some(self.temp_value(&format!("{}({})", f, argv[0]))));
        }

        let call2 = match name {
            "pecah" => Some("amba_text_pecah"),
            "gabung" => Some("amba_text_gabung"),
            "golek" => Some("amba_text_golek"),
            "wiwiti" => Some("amba_text_wiwiti"),
            "pungkasan" => Some("amba_text_pungkasan"),
            "min" => Some("amba_num_min"),
            "maks" => Some("amba_num_maks"),
            "atan2" => Some("amba_num_atan2"),
            "indeks" => Some("amba_coll_indeks"),
            "ana_kunci" => Some("amba_coll_ana_kunci"),
            "jupuk" => Some("amba_coll_jupuk"),
            "buang_kunci" => Some("amba_coll_buang_kunci"),
            "tulis_berkas" => Some("amba_file_tulis"),
            "set_env" => Some("amba_env_set"),
            "acak_rentang" => Some("amba_sys_acak_rentang"),
            "py_ambil" => Some("amba_py_ambil"),
            "py_ana" => Some("amba_py_ana"),
            _ => None,
        };
        if let Some(f) = call2 {
            arity(2)?;
            return Ok(Some(self.temp_value(&format!(
                "{}({}, {})",
                f, argv[0], argv[1]
            ))));
        }

        if name == "ganti" {
            arity(3)?;
            return Ok(Some(self.temp_value(&format!(
                "amba_text_ganti({}, {}, {})",
                argv[0], argv[1], argv[2]
            ))));
        }

        if name == "py_panggil_kw" {
            arity(4)?;
            return Ok(Some(self.temp_value(&format!(
                "amba_py_panggil_kw({}, {}, {}, {})",
                argv[0], argv[1], argv[2], argv[3]
            ))));
        }

        if name == "py_panggil" || name == "py_set" {
            arity(3)?;
            let function = if name == "py_panggil" {
                "amba_py_panggil"
            } else {
                "amba_py_set"
            };
            return Ok(Some(self.temp_value(&format!(
                "{}({}, {}, {})",
                function, argv[0], argv[1], argv[2]
            ))));
        }

        let result = match name {
            "omong" => {
                let arr = self.args_array(&argv);
                self.temp_value(&format!("(amba_print({}, {}, 1), amba_null())", argc, arr))
            }
            "raimu" => {
                let arr = self.args_array(&argv);
                self.temp_value(&format!("(amba_print({}, {}, 0), amba_null())", argc, arr))
            }
            "takon" => {
                if argc > 1 {
                    return Err(self.err(span, "takon() butuh 0 utawa 1 argumen"));
                }
                let arr = self.args_array(&argv);
                self.temp_value(&format!("amba_input({}, {})", argc, arr))
            }
            "dawa" => {
                arity(1)?;
                self.temp_value(&format!("amba_len({})", argv[0]))
            }
            "dorong" => {
                arity(2)?;
                self.temp_value(&format!("amba_push({}, {})", argv[0], argv[1]))
            }
            "buang" => {
                arity(1)?;
                self.temp_value(&format!("amba_pop({})", argv[0]))
            }
            "kunci" => {
                arity(1)?;
                self.temp_value(&format!("amba_keys({})", argv[0]))
            }
            "sabar" => {
                arity(1)?;
                self.temp_value(&format!("amba_sleep({})", argv[0]))
            }
            "alokasi" => {
                arity(1)?;
                self.temp_value(&format!("amba_alokasi({})", argv[0]))
            }
            "bebas" => {
                arity(1)?;
                self.temp_value(&format!("amba_free_ptr({})", argv[0]))
            }
            "tulis" => {
                arity(2)?;
                self.temp_value(&format!("amba_write_ptr({}, {})", argv[0], argv[1]))
            }
            _ => unreachable!(),
        };
        Ok(Some(result))
    }

    fn assign(
        &mut self,
        op: &AssignOp,
        target: &Expr,
        value: &Expr,
        span: Span,
    ) -> Result<String> {
        match &target.kind {
            ExprKind::Ident(name) => {
                let reference = self
                    .lookup_value(name, target.span)?
                    .ok_or_else(|| self.err(target.span, format!("variabel '{}' ora ditemokake", name)))?;
                let (c_name, mutable, ty) = match reference {
                    ValueRef::Local(v) => (v.c_name, v.mutable, v.type_ref),
                    ValueRef::Global(v) => (v.c_name, v.mutable, v.type_ref),
                };
                if !mutable {
                    return Err(self.err(target.span, format!("variabel '{}' iku saklek", name)));
                }
                let rhs = self.expr(value)?;
                let new_val = if *op == AssignOp::Assign {
                    rhs
                } else {
                    let current = self.temp_value(&c_name);
                    self.binary_assign(op, &current, &rhs)
                };
                let t = self.temp_value(&new_val);
                if let Some(ty) = &ty {
                    self.emit_type_check(&t, ty, &format!("variabel '{}'", name))?;
                }
                self.line(format!("{} = {};", c_name, t));
                Ok(t)
            }
            ExprKind::Index { object, index } => {
                let obj = self.expr(object)?;
                let idx = self.expr(index)?;
                let rhs = self.expr(value)?;
                let new_val = if *op == AssignOp::Assign {
                    rhs
                } else {
                    let current = self.temp_value(&format!("amba_index_get({}, {})", obj, idx));
                    self.binary_assign(op, &current, &rhs)
                };
                let t = self.temp_value(&new_val);
                self.line(format!("amba_index_set({}, {}, {});", obj, idx, t));
                Ok(t)
            }
            ExprKind::Field { object, field } => {
                if let ExprKind::Ident(ns) = &object.kind {
                    if !self.has_value_name(ns)? {
                        if let Some(sym) = self.module_symbol(ns, field, span)? {
                            if let Symbol::Global { .. } = sym {
                                let gref = self
                                    .global_ref(sym)?
                                    .ok_or_else(|| self.err(span, "global ora ditemokake"))?;
                                if !gref.mutable {
                                    return Err(self.err(
                                        span,
                                        format!("'{}.{}' iku saklek", ns, field),
                                    ));
                                }
                                let rhs = self.expr(value)?;
                                let new_val = if *op == AssignOp::Assign {
                                    rhs
                                } else {
                                    let current = self.temp_value(&gref.c_name);
                                    self.binary_assign(op, &current, &rhs)
                                };
                                let t = self.temp_value(&new_val);
                                if let Some(ty) = &gref.type_ref {
                                    self.emit_type_check(
                                        &t,
                                        ty,
                                        &format!("'{}.{}'", ns, field),
                                    )?;
                                }
                                self.line(format!("{} = {};", gref.c_name, t));
                                return Ok(t);
                            }
                        }
                    }
                }
                let obj = self.expr(object)?;
                let rhs = self.expr(value)?;
                let caller = self.caller_expr();
                let new_val = if *op == AssignOp::Assign {
                    rhs
                } else {
                    let current = self.temp_value(&format!(
                        "amba_field_get({}, {}, {})",
                        obj,
                        c_string(field),
                        caller
                    ));
                    self.binary_assign(op, &current, &rhs)
                };
                let t = self.temp_value(&new_val);
                self.line(format!(
                    "amba_field_set({}, {}, {}, {});",
                    obj,
                    c_string(field),
                    t,
                    caller
                ));
                Ok(t)
            }
            _ => Err(self.err(span, "target assignment ora valid")),
        }
    }

    fn binary_assign(&mut self, op: &AssignOp, left: &str, right: &str) -> String {
        match op {
            AssignOp::Add => format!("amba_op_add({}, {})", left, right),
            AssignOp::Sub => format!("amba_op_sub({}, {})", left, right),
            AssignOp::Mul => format!("amba_op_mul({}, {})", left, right),
            AssignOp::Div => format!("amba_op_div({}, {})", left, right),
            AssignOp::Mod => format!("amba_op_mod({}, {})", left, right),
            AssignOp::Assign => unreachable!(),
        }
    }

    fn lvalue_pointer(&mut self, expr: &Expr) -> Result<String> {
        match &expr.kind {
            ExprKind::Ident(name) => match self.lookup_value(name, expr.span)? {
                Some(ValueRef::Local(v)) => Ok(format!("(AmbaValue*)&{}", v.c_name)),
                Some(ValueRef::Global(v)) => Ok(format!("(AmbaValue*)&{}", v.c_name)),
                None => Err(self.err(
                    expr.span,
                    format!("variabel '{}' ora ditemokake", name),
                )),
            },
            ExprKind::Index { object, index } => {
                let obj = self.expr(object)?;
                let idx = self.expr(index)?;
                Ok(self.temp_ptr(&format!("amba_index_cell({}, {})", obj, idx)))
            }
            ExprKind::Field { object, field } => {
                if let ExprKind::Ident(ns) = &object.kind {
                    if !self.has_value_name(ns)? {
                        if let Some(Symbol::Global { .. }) = self.module_symbol(ns, field, expr.span)? {
                            let sym = self
                                .module_symbol(ns, field, expr.span)?
                                .expect("global");
                            let gref = self
                                .global_ref(sym)?
                                .ok_or_else(|| self.err(expr.span, "global ora ditemokake"))?;
                            return Ok(format!("(AmbaValue*)&{}", gref.c_name));
                        }
                    }
                }
                let obj = self.expr(object)?;
                let caller = self.caller_expr();
                Ok(self.temp_ptr(&format!(
                    "amba_field_cell({}, {}, {})",
                    obj,
                    c_string(field),
                    caller
                )))
            }
            _ => Err(self.err(
                expr.span,
                "'pinjam'/'alamat' butuh variabel, indeks, utawa field",
            )),
        }
    }
}

fn stmt_has_try(stmt: &Stmt) -> bool {
    match &stmt.kind {
        StmtKind::Try { .. } => true,
        StmtKind::Block(body) => body.iter().any(stmt_has_try),
        StmtKind::If {
            then_branch,
            else_branch,
            ..
        } => {
            then_branch.iter().any(stmt_has_try)
                || else_branch.as_ref().map(|s| stmt_has_try(s)).unwrap_or(false)
        }
        StmtKind::While { body, .. }
        | StmtKind::ForEach { body, .. }
        | StmtKind::DoUntil { body, .. }
        | StmtKind::Baku(body) => body.iter().any(stmt_has_try),
        StmtKind::Labeled { body, .. } => stmt_has_try(body),
        StmtKind::Match { arms, default, .. } => {
            arms.iter().any(|a| a.body.iter().any(stmt_has_try))
                || default
                    .as_ref()
                    .map(|b| b.iter().any(stmt_has_try))
                    .unwrap_or(false)
        }
        _ => false,
    }
}

fn c_string(s: &str) -> String {
    c_bytes_literal(s.as_bytes())
}

fn c_bytes_literal(bytes: &[u8]) -> String {
    let mut out = String::from("\"");
    for &b in bytes {
        match b {
            b'"' => out.push_str("\\\""),
            b'\\' => out.push_str("\\\\"),
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            b'\t' => out.push_str("\\t"),
            0x20..=0x7e => out.push(b as char),
            _ => out.push_str(&format!("\\{:03o}", b)),
        }
    }
    out.push('"');
    out
}

fn expr_stmt(e: Expr, span: Span) -> Stmt {
    Stmt {
        kind: StmtKind::Expr(e),
        span,
    }
}

fn dorong_stmt(target: &str, value: &Expr, span: Span) -> Stmt {
    let callee = Expr {
        kind: ExprKind::Ident("dorong".to_string()),
        span,
    };
    let target = Expr {
        kind: ExprKind::Ident(target.to_string()),
        span,
    };
    expr_stmt(
        Expr {
            kind: ExprKind::Call {
                callee: Box::new(callee),
                args: vec![target, value.clone()],
                named: Vec::new(),
            },
            span,
        },
        span,
    )
}

fn guard_stmt(guard: &Option<Box<Expr>>, body: Stmt, span: Span) -> Stmt {
    match guard {
        Some(g) => Stmt {
            kind: StmtKind::If {
                cond: (**g).clone(),
                then_branch: vec![body],
                else_branch: None,
            },
            span,
        },
        None => body,
    }
}
