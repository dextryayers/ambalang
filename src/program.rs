use crate::ast::*;
use crate::error::{Diag, Result};
use crate::lexer::Lexer;
use crate::parser;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ClassKey {
    pub module: usize,
    pub item: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EnumKey {
    pub module: usize,
    pub item: usize,
}

#[derive(Clone, Copy, Debug)]
pub enum Symbol {
    Function { module: usize, item: usize },
    Class { module: usize, item: usize },
    Enum { module: usize, item: usize },
    Global { module: usize, item: usize },
    Type { module: usize, item: usize },
}

impl Symbol {
    pub fn module(&self) -> usize {
        match self {
            Symbol::Function { module, .. }
            | Symbol::Class { module, .. }
            | Symbol::Enum { module, .. }
            | Symbol::Global { module, .. }
            | Symbol::Type { module, .. } => *module,
        }
    }

    pub fn item(&self) -> usize {
        match self {
            Symbol::Function { item, .. }
            | Symbol::Class { item, .. }
            | Symbol::Enum { item, .. }
            | Symbol::Global { item, .. }
            | Symbol::Type { item, .. } => *item,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuiltinType {
    Angka,
    Desimal,
    Teks,
    Logika,
    Larik,
    Objek,
    Kosong,
    Janji,
    Penunjuk,
    Pinjaman,
}

impl BuiltinType {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "angka" => Some(BuiltinType::Angka),
            "desimal" => Some(BuiltinType::Desimal),
            "teks" => Some(BuiltinType::Teks),
            "logika" => Some(BuiltinType::Logika),
            "larik" => Some(BuiltinType::Larik),
            "objek" => Some(BuiltinType::Objek),
            "kosong" => Some(BuiltinType::Kosong),
            "janji" => Some(BuiltinType::Janji),
            "penunjuk" => Some(BuiltinType::Penunjuk),
            "pinjaman" => Some(BuiltinType::Pinjaman),
            _ => None,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            BuiltinType::Angka => "angka",
            BuiltinType::Desimal => "desimal",
            BuiltinType::Teks => "teks",
            BuiltinType::Logika => "logika",
            BuiltinType::Larik => "larik",
            BuiltinType::Objek => "objek",
            BuiltinType::Kosong => "kosong",
            BuiltinType::Janji => "janji",
            BuiltinType::Penunjuk => "penunjuk",
            BuiltinType::Pinjaman => "pinjaman",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum ResolvedType {
    Builtin(BuiltinType),
    Class(ClassKey),
    Enum(EnumKey),
}

#[derive(Debug)]
pub struct ImportBinding {
    pub alias: String,
    pub target: usize,
}

#[derive(Debug)]
pub struct ModuleData {
    pub path: PathBuf,
    pub package: String,
    pub ast: ModuleAst,
    pub imports: Vec<ImportBinding>,
    pub symbols: HashMap<String, Symbol>,
    pub exports: HashMap<String, Symbol>,
    pub loading: bool,
    /// Deklarasi ing berkas `.sirah`: indeks item header -> (modul, item)
    /// implementasi ing berkas `.amb` pasangane.
    pub linked: HashMap<usize, (usize, usize)>,
}

pub struct Program {
    pub modules: Vec<ModuleData>,
    pub main: usize,
    pub order: Vec<usize>,
}

pub fn load_program(path: &Path) -> Result<Program> {
    let package_roots = crate::paket::import_roots(path).map_err(Diag::new)?;
    let mut loader = Loader {
        modules: Vec::new(),
        by_path: HashMap::new(),
        stack: Vec::new(),
        package_roots,
    };
    let main = loader.load_file(path)?;
    let mut program = Program {
        modules: loader.modules,
        main,
        order: Vec::new(),
    };
    program.finalize()?;
    crate::types::check_program(&program)?;
    crate::borrow::check_program(&program)?;
    Ok(program)
}

struct Loader {
    modules: Vec<ModuleData>,
    by_path: HashMap<PathBuf, usize>,
    stack: Vec<usize>,
    package_roots: Vec<(String, PathBuf)>,
}

fn source_with_extension(mut path: PathBuf) -> PathBuf {
    if path.extension().is_none() {
        // Yen loro-lorone ana, header `.sirah` minangka pasuryan umum.
        if path.with_extension("sirah").exists() {
            path.set_extension("sirah");
        } else {
            path.set_extension("amb");
        }
    }
    path
}

impl Loader {
    fn resolve_package_import(&self, raw_path: &str) -> Option<PathBuf> {
        for (name, root) in &self.package_roots {
            let prefix = format!("{name}/");
            let relative = raw_path.strip_prefix(&prefix).unwrap_or(raw_path);
            for base in [root.clone(), root.join("src")] {
                let full = source_with_extension(base.join(relative));
                if full.exists() {
                    return Some(full);
                }
            }
        }
        None
    }

    fn load_file(&mut self, path: &Path) -> Result<usize> {
        let virtual_key = crate::pustaka::normalize(path);
        let (key, source) = match crate::pustaka::source_for(&virtual_key) {
            Some(source) => (virtual_key, source.to_string()),
            None => {
                let canon = std::fs::canonicalize(path).map_err(|e| {
                    Diag::new(format!(
                        "ora bisa mbukak '{}': {}",
                        path.display(),
                        e
                    ))
                })?;
                let source = std::fs::read_to_string(&canon).map_err(|e| {
                    Diag::new(format!("ora bisa maca '{}': {}", canon.display(), e))
                })?;
                (canon, source)
            }
        };

        if let Some(&id) = self.by_path.get(&key) {
            if self.modules[id].loading {
                let mut chain: Vec<String> = self
                    .stack
                    .iter()
                    .map(|&m| self.modules[m].path.display().to_string())
                    .collect();
                chain.push(key.display().to_string());
                return Err(Diag::new(format!("impor siklus: {}", chain.join(" -> "))));
            }
            return Ok(id);
        }

        let tokens = Lexer::new(&source)
            .tokenize()
            .map_err(|d| d.with_path(&key))?;
        let mut ast = parser::parse_program(tokens).map_err(|d| d.with_path(&key))?;
        ast.path = key.clone();

        let package = if let Some(pkg) = &ast.package {
            pkg.name.clone()
        } else {
            sanitize_package(&key)
        };

        let mut import_specs = Vec::new();
        for item in &ast.items {
            if let ItemKind::Import(imp) = &item.kind {
                import_specs.push((imp.path.clone(), imp.alias.clone(), imp.span));
            }
        }

        let id = self.modules.len();
        self.by_path.insert(key.clone(), id);
        self.modules.push(ModuleData {
            path: key.clone(),
            package,
            ast,
            imports: Vec::new(),
            symbols: HashMap::new(),
            exports: HashMap::new(),
            loading: true,
            linked: HashMap::new(),
        });
        self.stack.push(id);

        if key.extension().and_then(|e| e.to_str()) == Some("sirah") {
            let impl_path = key.with_extension("amb");
            let impl_id = if impl_path.exists() {
                Some(self.load_file(&impl_path)?)
            } else {
                None
            };
            if let Some(impl_id) = impl_id {
                if self.modules[impl_id].package == self.modules[id].package {
                    self.modules[impl_id].package =
                        format!("{}__sirah", self.modules[impl_id].package);
                }
            }
            self.link_sirah(id, impl_id)?;
        }

        for (raw_path, alias, span) in import_specs {
            let mut full = if Path::new(&raw_path).is_absolute() {
                PathBuf::from(&raw_path)
            } else {
                key.parent()
                    .unwrap_or_else(|| Path::new("."))
                    .join(&raw_path)
            };
            full = source_with_extension(full);
            if !full.exists() {
                if crate::pustaka::looks_like_std(&raw_path) {
                    full = crate::pustaka::virtual_import_path(&raw_path);
                } else if let Some(found) = self.resolve_package_import(&raw_path) {
                    full = found;
                }
            }
            let target = self
                .load_file(&full)
                .map_err(|d| d.with_path(&key).with_span(span))?;
            let alias = alias.unwrap_or_else(|| self.modules[target].package.clone());
            if let Some(existing) = self.modules[id]
                .imports
                .iter()
                .find(|b| b.alias == alias)
            {
                return Err(Diag::at(
                    span,
                    format!(
                        "alias impor '{}' wis dipakai kanggo '{}'",
                        alias,
                        self.modules[existing.target].package
                    ),
                )
                .with_path(&key));
            }
            self.modules[id].imports.push(ImportBinding { alias, target });
        }

        self.stack.pop();
        self.modules[id].loading = false;
        Ok(id)
    }

    /// Nyambungake deklarasi header `.sirah` karo badan fungsi ing `.amb`.
    fn link_sirah(&mut self, header: usize, implementation: Option<usize>) -> Result<()> {
        let mut links = HashMap::new();
        let items = self.modules[header].ast.items.clone();
        for (idx, item) in items.iter().enumerate() {
            let ItemKind::Function(decl) = &item.kind else {
                continue;
            };
            if !decl.is_decl {
                continue;
            }
            let Some(impl_id) = implementation else {
                return Err(Diag::at(
                    decl.span,
                    format!(
                        "deklarasi '{}' butuh implementasi ing berkas '.amb' pasangan",
                        decl.name
                    ),
                )
                .with_path(&self.modules[header].path));
            };
            let target = self.modules[impl_id]
                .ast
                .items
                .iter()
                .position(|it| matches!(&it.kind, ItemKind::Function(f) if f.name == decl.name));
            let Some(target) = target else {
                return Err(Diag::at(
                    decl.span,
                    format!(
                        "deklarasi '{}' ora diimplementasi ing '{}'",
                        decl.name,
                        self.modules[impl_id].path.display()
                    ),
                )
                .with_path(&self.modules[header].path));
            };
            let ItemKind::Function(body) = &self.modules[impl_id].ast.items[target].kind else {
                unreachable!();
            };
            if decl.params.len() != body.params.len() {
                return Err(Diag::at(
                    decl.span,
                    format!(
                        "'{}' dideklarasikake kanthi {} parameter nanging diimplementasi kanthi {}",
                        decl.name,
                        decl.params.len(),
                        body.params.len()
                    ),
                )
                .with_path(&self.modules[header].path));
            }
            for (h, b) in decl.params.iter().zip(body.params.iter()) {
                if let (Some(ht), Some(bt)) = (&h.type_ann, &b.type_ann) {
                    if ht != bt {
                        return Err(Diag::at(
                            h.span,
                            format!(
                                "parameter '{}' ing deklarasi '{}' yaiku {}, nanging {} ing implementasi",
                                h.name, decl.name, ht, bt
                            ),
                        )
                        .with_path(&self.modules[header].path));
                    }
                }
            }
            if let (Some(hr), Some(br)) = (&decl.ret_type, &body.ret_type) {
                if hr != br {
                    return Err(Diag::at(
                        decl.span,
                        format!(
                            "nilai balik '{}' yaiku {}, nanging {} ing implementasi",
                            decl.name, hr, br
                        ),
                    )
                    .with_path(&self.modules[header].path));
                }
            }
            if decl.is_async != body.is_async {
                return Err(Diag::at(
                    decl.span,
                    format!("'{}': barengan ora cocog antarane deklarasi lan implementasi", decl.name),
                )
                .with_path(&self.modules[header].path));
            }
            links.insert(idx, (impl_id, target));
        }
        self.modules[header].linked = links;
        Ok(())
    }
}

/// Ngurutake argumen jeneng menyang posisi parameter.
///
/// Lubang mung kena ing mburi: parameter tanpa nilai mung diidini yen ora ana
/// parameter sawise dheweke sing diwenehi nilai.
pub fn bind_named_args(
    params: &[Param],
    args: &[Expr],
    named: &[NamedArg],
) -> std::result::Result<Vec<Expr>, String> {
    if named.is_empty() {
        return Ok(args.to_vec());
    }
    if args.len() > params.len() {
        return Err(format!(
            "akeh banget argumen posisional: {} saka {}",
            args.len(),
            params.len()
        ));
    }
    let mut slots: Vec<Option<Expr>> = vec![None; params.len()];
    for (i, a) in args.iter().enumerate() {
        slots[i] = Some(a.clone());
    }
    for n in named {
        let idx = params
            .iter()
            .position(|p| p.name == n.name)
            .ok_or_else(|| format!("parameter '{}' ora ana", n.name))?;
        if slots[idx].is_some() {
            return Err(format!("parameter '{}' diwenehi kaping pindho", n.name));
        }
        slots[idx] = Some(n.value.clone());
    }
    let Some(last) = slots.iter().rposition(|s| s.is_some()) else {
        return Ok(Vec::new());
    };
    for (i, slot) in slots.iter().enumerate().take(last + 1) {
        if slot.is_none() {
            return Err(format!(
                "parameter '{}' kudu diwenehi amarga '{}' diwenehi",
                params[i].name, params[last].name
            ));
        }
    }
    Ok(slots.into_iter().take(last + 1).flatten().collect())
}

fn sanitize_package(path: &Path) -> String {
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "modul".to_string());
    let mut out = String::new();
    for c in stem.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            out.push(c);
        } else {
            out.push('_');
        }
    }
    if out.is_empty() {
        out.push_str("modul");
    }
    if out.chars().next().unwrap().is_ascii_digit() {
        out.insert(0, '_');
    }
    out
}

impl Program {
    fn finalize(&mut self) -> Result<()> {
        let mut packages: HashMap<String, usize> = HashMap::new();
        for (mid, module) in self.modules.iter().enumerate() {
            if let Some(prev) = packages.insert(module.package.clone(), mid) {
                return Err(Diag::new(format!(
                    "paket '{}' dipakai dening '{}' lan '{}'",
                    module.package,
                    self.modules[prev].path.display(),
                    module.path.display()
                ))
                .with_path(&module.path));
            }
        }

        for mid in 0..self.modules.len() {
            let mut found: Vec<(String, Symbol, Span, bool)> = Vec::new();
            for (idx, item) in self.modules[mid].ast.items.iter().enumerate() {
                match &item.kind {
                    ItemKind::Function(f) => {
                        let sym = if f.is_decl {
                            let (module, item) = self.modules[mid].linked.get(&idx).copied().ok_or_else(
                                || {
                                    Diag::at(
                                        f.span,
                                        format!("deklarasi '{}' ora duwe implementasi", f.name),
                                    )
                                    .with_path(&self.modules[mid].path)
                                },
                            )?;
                            Symbol::Function { module, item }
                        } else {
                            Symbol::Function { module: mid, item: idx }
                        };
                        found.push((f.name.clone(), sym, f.span, item.exported));
                    }
                    ItemKind::Class(c) => found.push((
                        c.name.clone(),
                        Symbol::Class { module: mid, item: idx },
                        c.span,
                        item.exported,
                    )),
                    ItemKind::Enum(e) => found.push((
                        e.name.clone(),
                        Symbol::Enum { module: mid, item: idx },
                        e.span,
                        item.exported,
                    )),
                    ItemKind::TypeAlias(t) => found.push((
                        t.name.clone(),
                        Symbol::Type { module: mid, item: idx },
                        t.span,
                        item.exported,
                    )),
                    ItemKind::Stmt(Stmt {
                        kind: StmtKind::VarDecl { name, .. },
                        span,
                    }) => found.push((
                        name.clone(),
                        Symbol::Global { module: mid, item: idx },
                        *span,
                        item.exported,
                    )),
                    _ => {}
                }
            }
            let mut symbols = HashMap::new();
            let mut exports = HashMap::new();
            for (name, sym, span, exported) in found {
                if let Some(_prev) = symbols.insert(name.clone(), sym) {
                    return Err(Diag::at(span, format!("jeneng '{}' dobel ing modul", name))
                        .with_path(&self.modules[mid].path));
                }
                if exported {
                    exports.insert(name, sym);
                }
            }
            self.modules[mid].symbols = symbols;
            self.modules[mid].exports = exports;
        }

        self.validate()?;
        self.order = self.compute_order()?;
        Ok(())
    }

    pub fn module_path(&self, mid: usize) -> &Path {
        &self.modules[mid].path
    }

    pub fn item(&self, mid: usize, idx: usize) -> &Item {
        &self.modules[mid].ast.items[idx]
    }

    pub fn function(&self, sym: Symbol) -> Option<&Function> {
        match sym {
            Symbol::Function { module, item } => match &self.modules[module].ast.items[item].kind {
                ItemKind::Function(f) => Some(f),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn class(&self, key: ClassKey) -> Option<&Class> {
        match &self.modules[key.module].ast.items[key.item].kind {
            ItemKind::Class(c) => Some(c),
            _ => None,
        }
    }

    pub fn enumeration(&self, key: EnumKey) -> Option<&EnumDecl> {
        match &self.modules[key.module].ast.items[key.item].kind {
            ItemKind::Enum(e) => Some(e),
            _ => None,
        }
    }

    pub fn global(&self, sym: Symbol) -> Option<(&str, bool, Option<&str>, Span)> {
        match sym {
            Symbol::Global { module, item } => {
                if let ItemKind::Stmt(Stmt {
                    kind:
                        StmtKind::VarDecl {
                            mutable,
                            name,
                            type_ann,
                            ..
                        },
                    span,
                }) = &self.modules[module].ast.items[item].kind
                {
                    Some((name, *mutable, type_ann.as_deref(), *span))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    pub fn lookup_symbol(&self, module: usize, name: &str) -> Result<Option<Symbol>> {
        if let Some(sym) = self.modules[module].symbols.get(name) {
            return Ok(Some(*sym));
        }
        let mut hits = Vec::new();
        for imp in &self.modules[module].imports {
            if let Some(sym) = self.modules[imp.target].exports.get(name) {
                hits.push((imp.alias.clone(), *sym));
            }
        }
        if hits.len() > 1 {
            let names: Vec<String> = hits.iter().map(|(a, _)| a.clone()).collect();
            return Err(Diag::new(format!(
                "jeneng '{}' ambigu, ditemokake ing paket: {}",
                name,
                names.join(", ")
            )));
        }
        Ok(hits.first().map(|(_, s)| *s))
    }

    pub fn resolve_qualified(
        &self,
        module: usize,
        namespace: &str,
        name: &str,
    ) -> Result<Option<Symbol>> {
        let Some(binding) = self.modules[module]
            .imports
            .iter()
            .find(|b| b.alias == namespace)
        else {
            return Ok(None);
        };
        if let Some(sym) = self.modules[binding.target].exports.get(name) {
            return Ok(Some(*sym));
        }
        Err(Diag::new(format!(
            "paket '{}' ora ngekspor '{}'",
            namespace, name
        )))
    }

    pub fn is_import_alias(&self, module: usize, name: &str) -> bool {
        self.modules[module]
            .imports
            .iter()
            .any(|b| b.alias == name)
    }

    pub fn resolve_type(&self, module: usize, name: &str) -> Result<ResolvedType> {
        self.resolve_type_inner(module, name, &mut HashSet::new())
    }

    fn resolve_type_inner(
        &self,
        module: usize,
        name: &str,
        visiting: &mut HashSet<(usize, usize)>,
    ) -> Result<ResolvedType> {
        if let Some((ns, rest)) = name.split_once('.') {
            if rest.contains('.') {
                return Err(Diag::new(format!("path tipe '{}' ora didhukung", name)));
            }
            let Some(binding) = self.modules[module]
                .imports
                .iter()
                .find(|b| b.alias == ns)
            else {
                return Err(Diag::new(format!("paket '{}' ora dingerteni", ns)));
            };
            let Some(sym) = self.modules[binding.target].exports.get(rest) else {
                return Err(Diag::new(format!(
                    "paket '{}' ora ngekspor tipe '{}'",
                    ns, rest
                )));
            };
            return self.resolve_type_symbol(*sym, visiting);
        }
        if let Some(b) = BuiltinType::from_name(name) {
            return Ok(ResolvedType::Builtin(b));
        }
        let Some(sym) = self.lookup_symbol(module, name)? else {
            return Err(Diag::new(format!("tipe '{}' ora dingerteni", name)));
        };
        self.resolve_type_symbol(sym, visiting)
    }

    fn resolve_type_symbol(
        &self,
        sym: Symbol,
        visiting: &mut HashSet<(usize, usize)>,
    ) -> Result<ResolvedType> {
        match sym {
            Symbol::Class { module, item } => Ok(ResolvedType::Class(ClassKey { module, item })),
            Symbol::Enum { module, item } => Ok(ResolvedType::Enum(EnumKey { module, item })),
            Symbol::Type { module, item } => {
                let key = (module, item);
                if !visiting.insert(key) {
                    return Err(Diag::new("siklus alias tipe"));
                }
                let alias = match &self.modules[module].ast.items[item].kind {
                    ItemKind::TypeAlias(t) => t,
                    _ => return Err(Diag::new("simbol dudu tipe")),
                };
                let r = self.resolve_type_inner(module, &alias.target, visiting);
                visiting.remove(&key);
                r
            }
            _ => Err(Diag::new("simbol iki dudu tipe")),
        }
    }

    fn validate(&self) -> Result<()> {
        for mid in 0..self.modules.len() {
            for item in &self.modules[mid].ast.items {
                if let ItemKind::TypeAlias(alias) = &item.kind {
                    self.resolve_type(mid, &alias.name)
                        .map_err(|d| d.with_span(alias.span).with_path(&self.modules[mid].path))?;
                }
            }
        }

        let mut done = HashSet::new();
        for mid in 0..self.modules.len() {
            for (idx, item) in self.modules[mid].ast.items.iter().enumerate() {
                if let ItemKind::Class(class) = &item.kind {
                    let mut visiting = HashSet::new();
                    self.validate_class(
                        ClassKey { module: mid, item: idx },
                        &mut visiting,
                        &mut done,
                    )
                    .map_err(|d| d.with_span(class.span).with_path(&self.modules[mid].path))?;
                }
            }
        }
        Ok(())
    }

    fn validate_class(
        &self,
        key: ClassKey,
        visiting: &mut HashSet<ClassKey>,
        done: &mut HashSet<ClassKey>,
    ) -> Result<()> {
        if done.contains(&key) {
            return Ok(());
        }
        if !visiting.insert(key) {
            return Err(Diag::new("siklus warisan kelas"));
        }
        let class = self
            .class(key)
            .ok_or_else(|| Diag::new("kelas ora ditemokake"))?;

        if let Some(parent_name) = &class.parent {
            match self.resolve_type(key.module, parent_name)? {
                ResolvedType::Class(parent) => {
                    self.validate_class(parent, visiting, done)?;
                }
                ResolvedType::Builtin(_) | ResolvedType::Enum(_) => {
                    return Err(Diag::new(format!(
                        "kelas '{}' ora bisa warisan saka '{}'",
                        class.name, parent_name
                    )));
                }
            }
        }

        let mut own = HashMap::new();
        for field in &class.fields {
            if let Some(_prev) = own.insert(field.name.clone(), field.span) {
                return Err(Diag::at(
                    field.span,
                    format!("field '{}' dobel ing kelas '{}'", field.name, class.name),
                ));
            }
            if let Some(t) = &field.type_ann {
                self.resolve_type(key.module, t)?;
            }
        }

        let mut ancestor = self.class_ancestor_fields(key)?;
        for field in &class.fields {
            if let Some(_span) = ancestor.remove(&field.name) {
                return Err(Diag::at(
                    field.span,
                    format!(
                        "field '{}' wis ana ing kelas induk; ora kena dideleng maneh",
                        field.name
                    ),
                ));
            }
        }

        for method in &class.methods {
            for param in &method.params {
                if let Some(t) = &param.type_ann {
                    self.resolve_type(key.module, t)?;
                }
            }
            if let Some(t) = &method.ret_type {
                self.resolve_type(key.module, t)?;
            }
        }

        visiting.remove(&key);
        done.insert(key);
        Ok(())
    }

    fn class_parent_key(&self, key: ClassKey) -> Result<Option<ClassKey>> {
        let class = self
            .class(key)
            .ok_or_else(|| Diag::new("kelas ora ditemokake"))?;
        let Some(name) = &class.parent else {
            return Ok(None);
        };
        match self.resolve_type(key.module, name)? {
            ResolvedType::Class(parent) => Ok(Some(parent)),
            ResolvedType::Builtin(_) | ResolvedType::Enum(_) => Err(Diag::new(format!(
                "induk kelas '{}' dudu kelas",
                name
            ))),
        }
    }

    fn class_ancestor_fields(&self, key: ClassKey) -> Result<HashMap<String, Span>> {
        let mut out = HashMap::new();
        let mut cur = self.class_parent_key(key)?;
        let mut guard = HashSet::new();
        while let Some(parent) = cur {
            if !guard.insert(parent) {
                return Err(Diag::new("siklus warisan kelas"));
            }
            let class = self
                .class(parent)
                .ok_or_else(|| Diag::new("kelas induk ora ditemokake"))?;
            for field in &class.fields {
                out.entry(field.name.clone()).or_insert(field.span);
            }
            cur = self.class_parent_key(parent)?;
        }
        Ok(out)
    }

    pub fn class_ancestors(&self, key: ClassKey) -> Result<Vec<ClassKey>> {
        let mut out = Vec::new();
        let mut cur = self.class_parent_key(key)?;
        let mut guard = HashSet::new();
        while let Some(parent) = cur {
            if !guard.insert(parent) {
                return Err(Diag::new("siklus warisan kelas"));
            }
            out.push(parent);
            cur = self.class_parent_key(parent)?;
        }
        Ok(out)
    }

    pub fn is_subclass(&self, child: ClassKey, base: ClassKey) -> Result<bool> {
        if child == base {
            return Ok(true);
        }
        Ok(self.class_ancestors(child)?.contains(&base))
    }

    fn compute_order(&self) -> Result<Vec<usize>> {
        let n = self.modules.len();
        let mut state = vec![0u8; n];
        let mut order = Vec::new();
        fn visit(program: &Program, mid: usize, state: &mut [u8], order: &mut Vec<usize>) -> Result<()> {
            match state[mid] {
                1 => return Err(Diag::new("siklus impor")),
                2 => return Ok(()),
                _ => {}
            }
            state[mid] = 1;
            for imp in &program.modules[mid].imports {
                visit(program, imp.target, state, order)?;
            }
            for (target, _) in program.modules[mid].linked.values() {
                visit(program, *target, state, order)?;
            }
            state[mid] = 2;
            order.push(mid);
            Ok(())
        }
        visit(self, self.main, &mut state, &mut order)?;
        Ok(order)
    }
}
