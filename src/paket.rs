//! Paket manager path-dependency kanggo proyek Ambalang.
//!
//! Manifest `ambalang.toml`:
//!
//! ```toml
//! [proyek]
//! jeneng = "app"
//! versi = "0.1.0"
//!
//! [dependensi.geo]
//! path = "../geo"
//! versi = "^0.1.0"
//! ```
//!
//! Kabeh dependensi minangka path lokal. Lockfile `ambalang.lock` nyathet
//! asil resolusi supaya urutan lan versi bisa dipriksa maneh. Compiler uga
//! nggunakake path dependensi kanggo nggoleki impor.

use std::collections::{BTreeMap, HashSet};
use std::env;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process;

pub const MANIFEST: &str = "ambalang.toml";
pub const LOCKFILE: &str = "ambalang.lock";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependency {
    pub name: String,
    pub path: PathBuf,
    pub constraint: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    pub path: PathBuf,
    pub root: PathBuf,
    pub name: String,
    pub version: String,
    pub dependencies: Vec<Dependency>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    pub name: String,
    pub version: String,
    pub root: PathBuf,
    pub manifest: PathBuf,
    pub dependencies: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lockfile {
    pub packages: BTreeMap<String, Package>,
}

#[derive(Default, Debug)]
struct Toml {
    sections: BTreeMap<String, BTreeMap<String, String>>,
}

impl Toml {
    fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.sections
            .get(section)
            .and_then(|entries| entries.get(key))
            .map(String::as_str)
    }
}

fn strip_comment(line: &str) -> String {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (index, c) in line.char_indices() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if c == '\\' && q == '"' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
        } else if c == '"' || c == '\'' {
            quote = Some(c);
        } else if c == '#' {
            return line[..index].to_string();
        }
    }
    line.to_string()
}

fn parse_value(raw: &str) -> Result<String, String> {
    let text = raw.trim();
    if text.starts_with('"') {
        if !text.ends_with('"') || text.len() < 2 {
            return Err("teks TOML ora ditutup".to_string());
        }
        let mut out = String::new();
        let mut chars = text[1..text.len() - 1].chars();
        while let Some(c) = chars.next() {
            if c != '\\' {
                out.push(c);
                continue;
            }
            let Some(escaped) = chars.next() else {
                return Err("escape TOML ora rampung".to_string());
            };
            match escaped {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                '\\' => out.push('\\'),
                '"' => out.push('"'),
                other => {
                    out.push('\\');
                    out.push(other);
                }
            }
        }
        return Ok(out);
    }
    if text.starts_with('\'') {
        if !text.ends_with('\'') || text.len() < 2 {
            return Err("teks TOML ora ditutup".to_string());
        }
        return Ok(text[1..text.len() - 1].to_string());
    }
    if text.is_empty() {
        return Err("nilai TOML kosong".to_string());
    }
    Ok(text.to_string())
}

fn parse_toml(text: &str) -> Result<Toml, String> {
    let mut doc = Toml::default();
    let mut section = String::new();

    for (index, raw) in text.lines().enumerate() {
        let line = strip_comment(raw).trim().to_string();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') {
            if !line.ends_with(']') {
                return Err(format!("baris {}: header TOML ora ditutup", index + 1));
            }
            let inner = line[1..line.len() - 1].trim();
            if inner.starts_with('[') || inner.ends_with(']') {
                return Err(format!(
                    "baris {}: tabel array TOML ora didhukung",
                    index + 1
                ));
            }
            if inner.is_empty() {
                return Err(format!("baris {}: header TOML kosong", index + 1));
            }
            section = inner.to_string();
            doc.sections.entry(section.clone()).or_default();
            continue;
        }

        let Some((key, value)) = line.split_once('=') else {
            return Err(format!("baris {}: butuh 'kunci = nilai'", index + 1));
        };
        let key = key.trim();
        if key.is_empty() {
            return Err(format!("baris {}: kunci TOML kosong", index + 1));
        }
        let value = parse_value(value).map_err(|e| format!("baris {}: {e}", index + 1))?;
        let entries = doc.sections.entry(section.clone()).or_default();
        if entries.insert(key.to_string(), value).is_some() {
            return Err(format!(
                "baris {}: kunci '{}' dobel ing [{}]",
                index + 1,
                key,
                if section.is_empty() { "root" } else { &section }
            ));
        }
    }
    Ok(doc)
}

fn escape_toml(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

fn valid_package_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

pub fn find_manifest(start: &Path) -> Option<PathBuf> {
    let canonical = fs::canonicalize(start).ok()?;
    let mut current = if canonical.is_dir() {
        canonical
    } else {
        canonical.parent()?.to_path_buf()
    };
    loop {
        let candidate = current.join(MANIFEST);
        if candidate.is_file() {
            return Some(candidate);
        }
        if !current.pop() {
            return None;
        }
    }
}

pub fn read_manifest(path: &Path) -> Result<Manifest, String> {
    let path = fs::canonicalize(path)
        .map_err(|e| format!("ora bisa mbukak manifest '{}': {e}", path.display()))?;
    let text = fs::read_to_string(&path)
        .map_err(|e| format!("ora bisa maca manifest '{}': {e}", path.display()))?;
    let doc = parse_toml(&text)
        .map_err(|e| format!("manifest '{}' ora valid: {e}", path.display()))?;
    let root = path
        .parent()
        .ok_or_else(|| format!("manifest '{}' ora duwe direktori", path.display()))?
        .to_path_buf();

    let name = doc
        .get("proyek", "jeneng")
        .map(str::to_string)
        .or_else(|| {
            root.file_name()
                .map(|name| name.to_string_lossy().to_string())
        })
        .unwrap_or_else(|| "proyek".to_string());
    if !valid_package_name(&name) {
        return Err(format!(
            "jeneng paket '{}' ora valid; gunakake huruf, angka, '_' utawa '-'",
            name
        ));
    }
    let version = doc
        .get("proyek", "versi")
        .unwrap_or("0.0.0")
        .to_string();

    let mut dependencies: Vec<Dependency> = Vec::new();
    if let Some(entries) = doc.sections.get("dependensi") {
        for (dep_name, value) in entries {
            if !valid_package_name(dep_name) {
                return Err(format!("jeneng dependensi '{}' ora valid", dep_name));
            }
            let declared = PathBuf::from(value);
            let path = if declared.is_absolute() {
                declared
            } else {
                root.join(declared)
            };
            dependencies.push(Dependency {
                name: dep_name.clone(),
                path,
                constraint: None,
            });
        }
    }
    for (section, entries) in &doc.sections {
        let Some(dep_name) = section.strip_prefix("dependensi.") else {
            continue;
        };
        if !valid_package_name(dep_name) {
            return Err(format!("jeneng dependensi '{}' ora valid", dep_name));
        }
        if dependencies.iter().any(|dep| dep.name == dep_name) {
            return Err(format!("dependensi '{}' dobel", dep_name));
        }
        let declared = entries
            .get("path")
            .ok_or_else(|| format!("dependensi '{}' butuh 'path'", dep_name))?;
        let declared = PathBuf::from(declared);
        let path = if declared.is_absolute() {
            declared
        } else {
            root.join(declared)
        };
        dependencies.push(Dependency {
            name: dep_name.to_string(),
            path,
            constraint: entries.get("versi").cloned(),
        });
    }
    dependencies.sort_by(|a, b| a.name.cmp(&b.name));

    Ok(Manifest {
        path,
        root,
        name,
        version,
        dependencies,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Version(u64, u64, u64);

fn parse_version(text: &str) -> Option<Version> {
    let core = text.split(['-', '+']).next().unwrap_or(text);
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some(Version(major, minor, patch))
}

fn satisfies_one(actual: Version, spec: &str) -> bool {
    let spec = spec.trim();
    if spec.is_empty() || spec == "*" {
        return true;
    }
    let (op, rest) = if let Some(rest) = spec.strip_prefix("^") {
        ("^", rest)
    } else if let Some(rest) = spec.strip_prefix("~") {
        ("~", rest)
    } else if let Some(rest) = spec.strip_prefix(">=") {
        (">=", rest)
    } else if let Some(rest) = spec.strip_prefix("<=") {
        ("<=", rest)
    } else if let Some(rest) = spec.strip_prefix(">") {
        (">", rest)
    } else if let Some(rest) = spec.strip_prefix("<") {
        ("<", rest)
    } else if let Some(rest) = spec.strip_prefix("=") {
        ("=", rest)
    } else {
        ("=", spec)
    };
    let Some(wanted) = parse_version(rest.trim()) else {
        return false;
    };
    match op {
        "^" => {
            if wanted.0 > 0 {
                actual.0 == wanted.0 && actual >= wanted
            } else if wanted.1 > 0 {
                actual.0 == 0 && actual.1 == wanted.1 && actual >= wanted
            } else {
                actual == wanted
            }
        }
        "~" => actual.0 == wanted.0 && actual.1 == wanted.1 && actual >= wanted,
        ">=" => actual >= wanted,
        "<=" => actual <= wanted,
        ">" => actual > wanted,
        "<" => actual < wanted,
        _ => actual == wanted,
    }
}

fn satisfies(actual: &str, constraint: &str) -> bool {
    let Some(actual) = parse_version(actual) else {
        return false;
    };
    constraint
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|part| !part.is_empty())
        .all(|part| satisfies_one(actual, part))
}

fn dependency_manifest(path: &Path) -> PathBuf {
    if path.is_file() {
        path.to_path_buf()
    } else {
        path.join(MANIFEST)
    }
}

pub fn resolve(root_manifest: &Path) -> Result<Lockfile, String> {
    let root_path = fs::canonicalize(root_manifest).map_err(|e| {
        format!(
            "ora bisa mbukak manifest '{}': {e}",
            root_manifest.display()
        )
    })?;
    let root = read_manifest(&root_path)?;
    let mut lock = Lockfile::default();
    let mut stack = vec![root_path];

    for dep in &root.dependencies {
        visit_dependency(
            &dep.path,
            dep.constraint.as_deref(),
            &root.name,
            &mut stack,
            &mut lock,
        )?;
    }
    Ok(lock)
}

fn visit_dependency(
    path: &Path,
    constraint: Option<&str>,
    parent: &str,
    stack: &mut Vec<PathBuf>,
    lock: &mut Lockfile,
) -> Result<(), String> {
    let manifest_path = dependency_manifest(path);
    let manifest_path = fs::canonicalize(&manifest_path).map_err(|e| {
        format!(
            "dependensi '{}' ora bisa dibukak ing '{}': {e}",
            parent,
            manifest_path.display()
        )
    })?;

    if let Some(position) = stack.iter().position(|item| item == &manifest_path) {
        let mut chain: Vec<String> = stack[position..]
            .iter()
            .map(|item| item.display().to_string())
            .collect();
        chain.push(manifest_path.display().to_string());
        return Err(format!("dependensi siklus: {}", chain.join(" -> ")));
    }

    let manifest = read_manifest(&manifest_path)?;
    if let Some(constraint) = constraint {
        if !satisfies(&manifest.version, constraint) {
            return Err(format!(
                "paket '{}' versi {} ora cocog karo syarat '{}' saka '{}'",
                manifest.name, manifest.version, constraint, parent
            ));
        }
    }
    if let Some(existing) = lock.packages.get(&manifest.name) {
        if existing.root == manifest.root {
            return Ok(());
        }
        return Err(format!(
            "jeneng paket '{}' dobel: '{}' lan '{}'",
            manifest.name,
            existing.root.display(),
            manifest.root.display()
        ));
    }

    stack.push(manifest_path.clone());
    lock.packages.insert(
        manifest.name.clone(),
        Package {
            name: manifest.name.clone(),
            version: manifest.version.clone(),
            root: manifest.root.clone(),
            manifest: manifest.path.clone(),
            dependencies: manifest
                .dependencies
                .iter()
                .map(|dep| dep.name.clone())
                .collect(),
        },
    );
    for dep in &manifest.dependencies {
        visit_dependency(
            &dep.path,
            dep.constraint.as_deref(),
            &manifest.name,
            stack,
            lock,
        )?;
    }
    stack.pop();
    Ok(())
}

pub fn import_roots(start: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let Some(manifest_path) = find_manifest(start) else {
        return Ok(Vec::new());
    };
    let manifest = read_manifest(&manifest_path)?;
    let lock = resolve(&manifest_path)?;
    let mut roots = vec![(manifest.name.clone(), manifest.root.clone())];
    for package in lock.packages.values() {
        roots.push((package.name.clone(), package.root.clone()));
    }
    let mut seen = HashSet::new();
    roots.retain(|(name, path)| seen.insert((name.clone(), path.clone())));
    Ok(roots)
}

fn relative_path(base: &Path, target: &Path) -> String {
    let base = fs::canonicalize(base).unwrap_or_else(|_| base.to_path_buf());
    let target = fs::canonicalize(target).unwrap_or_else(|_| target.to_path_buf());

    #[cfg(windows)]
    {
        let base_prefix = base.components().next();
        let target_prefix = target.components().next();
        let same_prefix = matches!(
            (base_prefix, target_prefix),
            (Some(Component::Prefix(a)), Some(Component::Prefix(b))) if a.kind() == b.kind()
        );
        if !same_prefix {
            return target.to_string_lossy().replace('\\', "/");
        }
    }

    let base_parts: Vec<Component> = base.components().collect();
    let target_parts: Vec<Component> = target.components().collect();
    let mut common = 0usize;
    while common < base_parts.len()
        && common < target_parts.len()
        && base_parts[common] == target_parts[common]
    {
        common += 1;
    }

    let mut out = PathBuf::new();
    for _ in common..base_parts.len() {
        out.push("..");
    }
    for part in &target_parts[common..] {
        out.push(part.as_os_str());
    }
    if out.as_os_str().is_empty() {
        ".".to_string()
    } else {
        out.to_string_lossy().replace('\\', "/")
    }
}

fn write_atomic(path: &Path, contents: &str) -> Result<(), String> {
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "ambalang".to_string());
    let tmp = path.with_file_name(format!(".{}.tmp-{}", file_name, process::id()));
    fs::write(&tmp, contents).map_err(|e| format!("ora bisa nulis '{}': {e}", tmp.display()))?;
    match fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(_) => {
            fs::copy(&tmp, path)
                .map_err(|e| format!("ora bisa nulis '{}': {e}", path.display()))?;
            let _ = fs::remove_file(&tmp);
            Ok(())
        }
    }
}

pub fn write_lock(manifest_path: &Path, lock: &Lockfile) -> Result<PathBuf, String> {
    let manifest = read_manifest(manifest_path)?;
    let lock_path = manifest.root.join(LOCKFILE);
    let mut text = String::from(
        "# Dibangkitkan dening 'ambalang paket'. Aja diowahi manual.\nversi_lock = 1\n",
    );
    for package in lock.packages.values() {
        text.push_str(&format!(
            "\n[paket.{}]\nversi = \"{}\"\npath = \"{}\"\nsumber = \"path\"\n",
            package.name,
            escape_toml(&package.version),
            escape_toml(&relative_path(&manifest.root, &package.root))
        ));
    }
    write_atomic(&lock_path, &text)?;
    Ok(lock_path)
}

fn read_lock(manifest_path: &Path) -> Result<Option<Lockfile>, String> {
    let manifest = read_manifest(manifest_path)?;
    let path = manifest.root.join(LOCKFILE);
    if !path.is_file() {
        return Ok(None);
    }
    let text = fs::read_to_string(&path)
        .map_err(|e| format!("ora bisa maca '{}': {e}", path.display()))?;
    let doc = parse_toml(&text).map_err(|e| format!("lockfile ora valid: {e}"))?;
    let mut lock = Lockfile::default();
    for (section, entries) in &doc.sections {
        let Some(name) = section.strip_prefix("paket.") else {
            continue;
        };
        let version = entries.get("versi").cloned().unwrap_or_default();
        let declared = entries
            .get("path")
            .ok_or_else(|| format!("lockfile: paket '{}' ora duwe path", name))?;
        let path = PathBuf::from(declared);
        let root = if path.is_absolute() {
            path
        } else {
            manifest.root.join(path)
        };
        let root = fs::canonicalize(&root).unwrap_or(root);
        lock.packages.insert(
            name.to_string(),
            Package {
                name: name.to_string(),
                version,
                manifest: root.join(MANIFEST),
                root,
                dependencies: Vec::new(),
            },
        );
    }
    Ok(Some(lock))
}

fn manifest_from_cwd() -> Result<PathBuf, String> {
    let cwd = env::current_dir().map_err(|e| format!("ora bisa maca direktori kerja: {e}"))?;
    find_manifest(&cwd).ok_or_else(|| {
        format!(
            "ambalang.toml ora ditemokake saka '{}'; lakokake 'ambalang paket init' dhisik",
            cwd.display()
        )
    })
}

pub fn cli(args: impl Iterator<Item = String>) -> Result<(), String> {
    let args: Vec<String> = args.collect();
    let Some(command) = args.first().map(String::as_str) else {
        print_help();
        return Ok(());
    };
    let rest = &args[1..];
    match command {
        "init" | "wiwiti" => cmd_init(rest),
        "tambah" | "add" => cmd_add(rest),
        "busak" | "remove" => cmd_remove(rest),
        "pasang" | "install" => cmd_install(rest),
        "dhaptar" | "list" => cmd_list(rest),
        "wit" | "tree" => cmd_tree(rest),
        "help" | "-h" | "--help" => {
            print_help();
            Ok(())
        }
        other => Err(format!(
            "printah paket '{other}' ora dingerteni; gunakake init, tambah, busak, pasang, dhaptar, utawa wit"
        )),
    }
}

fn print_help() {
    println!("PANGUUNAAN: ambalang paket <printah>");
    println!();
    println!("  init [direktori]              Gawe ambalang.toml");
    println!("  tambah <jeneng> <path>        Tambah dependensi path");
    println!("  busak <jeneng>                Busak dependensi");
    println!("  pasang                        Resolve lan tulis ambalang.lock");
    println!("  dhaptar                       Tampilake dependensi lan lock");
    println!("  wit                           Tampilake wit dependensi");
}

fn cmd_init(args: &[String]) -> Result<(), String> {
    if args.len() > 1 {
        return Err("panggunaan: ambalang paket init [direktori]".to_string());
    }
    let dir = match args.first() {
        Some(arg) => PathBuf::from(arg),
        None => env::current_dir().map_err(|e| format!("ora bisa maca direktori kerja: {e}"))?,
    };
    fs::create_dir_all(&dir).map_err(|e| format!("ora bisa nggawe '{}': {e}", dir.display()))?;
    let manifest_path = dir.join(MANIFEST);
    if manifest_path.exists() {
        return Err(format!("manifest wis ana: {}", manifest_path.display()));
    }
    let name = dir
        .canonicalize()
        .ok()
        .and_then(|path| path.file_name().map(|name| name.to_string_lossy().to_string()))
        .unwrap_or_else(|| "proyek".to_string());
    let name: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
        .collect();
    let text = format!("[proyek]\njeneng = \"{}\"\nversi = \"0.1.0\"\n\n[dependensi]\n", escape_toml(&name));
    write_atomic(&manifest_path, &text)?;
    println!("{}", manifest_path.display());
    Ok(())
}

fn cmd_add(args: &[String]) -> Result<(), String> {
    let mut name: Option<String> = None;
    let mut path: Option<String> = None;
    let mut constraint: Option<String> = None;
    let mut index = 0usize;
    while index < args.len() {
        match args[index].as_str() {
            "--versi" => {
                index += 1;
                constraint = Some(
                    args.get(index)
                        .ok_or_else(|| "'--versi' butuh nilai".to_string())?
                        .clone(),
                );
            }
            other if name.is_none() => name = Some(other.to_string()),
            other if path.is_none() => path = Some(other.to_string()),
            other => return Err(format!("argumen '{}' ora dingerteni", other)),
        }
        index += 1;
    }
    let name = name.ok_or_else(|| "panggunaan: ambalang paket tambah <jeneng> <path>".to_string())?;
    let path = path.ok_or_else(|| "panggunaan: ambalang paket tambah <jeneng> <path>".to_string())?;
    if !valid_package_name(&name) {
        return Err(format!("jeneng paket '{}' ora valid", name));
    }
    let manifest_path = manifest_from_cwd()?;
    let manifest = read_manifest(&manifest_path)?;
    let target = PathBuf::from(&path);
    let target = if target.is_absolute() {
        target
    } else {
        env::current_dir()
            .map_err(|e| format!("ora bisa maca direktori kerja: {e}"))?
            .join(target)
    };
    if !target.is_dir() {
        return Err(format!("path dependensi ora dadi direktori: {}", target.display()));
    }
    let stored = relative_path(&manifest.root, &target);
    let original = fs::read_to_string(&manifest_path)
        .map_err(|e| format!("ora bisa maca '{}': {e}", manifest_path.display()))?;
    let updated = add_dependency_text(&original, &name, &stored, constraint.as_deref());
    write_atomic(&manifest_path, &updated)?;
    match install_at(&manifest_path) {
        Ok((lock_path, count)) => {
            println!("dependensi '{}' ditambahake", name);
            println!("lock: {} ({} paket)", lock_path.display(), count);
            Ok(())
        }
        Err(error) => {
            let _ = write_atomic(&manifest_path, &original);
            Err(error)
        }
    }
}

fn cmd_remove(args: &[String]) -> Result<(), String> {
    if args.len() != 1 {
        return Err("panggunaan: ambalang paket busak <jeneng>".to_string());
    }
    let name = &args[0];
    let manifest_path = manifest_from_cwd()?;
    let original = fs::read_to_string(&manifest_path)
        .map_err(|e| format!("ora bisa maca '{}': {e}", manifest_path.display()))?;
    let Some(updated) = remove_dependency_text(&original, name) else {
        return Err(format!("dependensi '{}' ora ana", name));
    };
    write_atomic(&manifest_path, &updated)?;
    match install_at(&manifest_path) {
        Ok((lock_path, count)) => {
            println!("dependensi '{}' dibusak", name);
            println!("lock: {} ({} paket)", lock_path.display(), count);
            Ok(())
        }
        Err(error) => {
            let _ = write_atomic(&manifest_path, &original);
            Err(error)
        }
    }
}

fn install_at(manifest_path: &Path) -> Result<(PathBuf, usize), String> {
    let lock = resolve(manifest_path)?;
    let path = write_lock(manifest_path, &lock)?;
    Ok((path, lock.packages.len()))
}

fn cmd_install(args: &[String]) -> Result<(), String> {
    if !args.is_empty() {
        return Err("panggunaan: ambalang paket pasang".to_string());
    }
    let manifest_path = manifest_from_cwd()?;
    let (lock_path, count) = install_at(&manifest_path)?;
    println!("lock: {} ({} paket)", lock_path.display(), count);
    Ok(())
}

fn cmd_list(args: &[String]) -> Result<(), String> {
    if !args.is_empty() {
        return Err("panggunaan: ambalang paket dhaptar".to_string());
    }
    let manifest_path = manifest_from_cwd()?;
    let manifest = read_manifest(&manifest_path)?;
    println!("{} {} ({})", manifest.name, manifest.version, manifest.path.display());
    if manifest.dependencies.is_empty() {
        println!("  (ora ana dependensi langsung)");
    }
    for dep in &manifest.dependencies {
        let version = read_manifest(&dependency_manifest(&dep.path))
            .map(|item| item.version)
            .unwrap_or_else(|_| "?".to_string());
        println!("  {} {} -> {}", dep.name, version, dep.path.display());
    }
    match read_lock(&manifest_path)? {
        Some(lock) => {
            println!("lock: {} paket", lock.packages.len());
            for package in lock.packages.values() {
                println!("  {} {} ({})", package.name, package.version, package.root.display());
            }
        }
        None => println!("lock: durung ana; lakokake 'ambalang paket pasang'"),
    }
    Ok(())
}

fn cmd_tree(args: &[String]) -> Result<(), String> {
    if !args.is_empty() {
        return Err("panggunaan: ambalang paket wit".to_string());
    }
    let manifest_path = manifest_from_cwd()?;
    let manifest = read_manifest(&manifest_path)?;
    let lock = resolve(&manifest_path)?;
    println!("{} {}", manifest.name, manifest.version);
    let mut seen = HashSet::new();
    print_tree(&manifest, &lock, "", &mut seen)?;
    Ok(())
}

fn print_tree(
    manifest: &Manifest,
    lock: &Lockfile,
    prefix: &str,
    seen: &mut HashSet<String>,
) -> Result<(), String> {
    for (index, dep) in manifest.dependencies.iter().enumerate() {
        let marker = if index + 1 == manifest.dependencies.len() { "`-- " } else { "|-- " };
        match lock.packages.get(&dep.name) {
            Some(package) => {
                println!("{prefix}{marker}{} {}", package.name, package.version);
                if seen.insert(package.name.clone()) {
                    let child = read_manifest(&package.manifest)?;
                    let next = format!("{prefix}{}", if index + 1 == manifest.dependencies.len() { "    " } else { "|   " });
                    print_tree(&child, lock, &next, seen)?;
                }
            }
            None => println!("{prefix}{marker}{} (ora ditemokake)", dep.name),
        }
    }
    Ok(())
}

fn section_bounds(lines: &[String], header: &str) -> Option<(usize, usize)> {
    let start = lines.iter().position(|line| line.trim() == header)?;
    let mut end = lines.len();
    for (index, line) in lines.iter().enumerate().skip(start + 1) {
        if line.trim_start().starts_with('[') {
            end = index;
            break;
        }
    }
    Some((start, end))
}

fn add_dependency_text(
    text: &str,
    name: &str,
    path: &str,
    constraint: Option<&str>,
) -> String {
    let header = format!("[dependensi.{name}]");
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    if let Some((start, end)) = section_bounds(&lines, &header) {
        let mut has_path = false;
        let mut has_version = false;
        for line in lines.iter_mut().take(end).skip(start + 1) {
            let trimmed = line.trim_start();
            if trimmed.starts_with("path") && trimmed.contains('=') {
                *line = format!("path = \"{}\"", escape_toml(path));
                has_path = true;
            } else if trimmed.starts_with("versi") && trimmed.contains('=') {
                match constraint {
                    Some(value) => {
                        *line = format!("versi = \"{}\"", escape_toml(value));
                        has_version = true;
                    }
                    None => {
                        *line = String::new();
                        has_version = true;
                    }
                }
            }
        }
        let mut insert_at = start + 1;
        if !has_path {
            lines.insert(insert_at, format!("path = \"{}\"", escape_toml(path)));
            insert_at += 1;
        }
        if let Some(value) = constraint {
            if !has_version {
                lines.insert(insert_at, format!("versi = \"{}\"", escape_toml(value)));
            }
        }
        return format!("{}\n", lines.join("\n").trim_end());
    }

    let mut out = text.trim_end().to_string();
    if !out.is_empty() {
        out.push_str("\n\n");
    }
    out.push_str(&header);
    out.push('\n');
    out.push_str(&format!("path = \"{}\"\n", escape_toml(path)));
    if let Some(value) = constraint {
        out.push_str(&format!("versi = \"{}\"\n", escape_toml(value)));
    }
    out
}

fn remove_dependency_text(text: &str, name: &str) -> Option<String> {
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let header = format!("[dependensi.{name}]");
    if let Some((start, end)) = section_bounds(&lines, &header) {
        lines.drain(start..end);
        return Some(format!("{}\n", lines.join("\n").trim_end()));
    }

    let flat_header = lines.iter().position(|line| line.trim() == "[dependensi]");
    if let Some(start) = flat_header {
        let end = section_bounds(&lines, "[dependensi]").map(|(_, end)| end).unwrap_or(lines.len());
        for index in (start + 1..end).rev() {
            let key = lines[index].split('=').next().unwrap_or("").trim();
            if key == name {
                lines.remove(index);
                return Some(format!("{}\n", lines.join("\n").trim_end()));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn temp_dir(tag: &str) -> PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = env::temp_dir().join(format!(
            "ambalang-paket-{}-{}-{}",
            process::id(),
            tag,
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(path: &Path, text: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, text).unwrap();
    }

    #[test]
    fn manifest_parses_project_and_path_dependencies() {
        let dir = temp_dir("manifest");
        write(
            &dir.join("lib/ambalang.toml"),
            "[proyek]\njeneng = \"lib\"\nversi = \"0.2.0\"\n",
        );
        write(
            &dir.join("ambalang.toml"),
            "[proyek]\njeneng = \"app\"\nversi = \"0.1.0\"\n\n[dependensi.lib]\npath = \"lib\"\nversi = \"^0.2.0\"\n",
        );
        let manifest = read_manifest(&dir.join("ambalang.toml")).unwrap();
        assert_eq!(manifest.name, "app");
        assert_eq!(manifest.version, "0.1.0");
        assert_eq!(manifest.dependencies.len(), 1);
        assert_eq!(manifest.dependencies[0].name, "lib");
        assert_eq!(manifest.dependencies[0].constraint.as_deref(), Some("^0.2.0"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn resolver_collects_transitive_packages_and_checks_versions() {
        let dir = temp_dir("resolve");
        write(
            &dir.join("base/ambalang.toml"),
            "[proyek]\njeneng = \"base\"\nversi = \"1.2.3\"\n",
        );
        write(
            &dir.join("mid/ambalang.toml"),
            "[proyek]\njeneng = \"mid\"\nversi = \"0.1.0\"\n\n[dependensi.base]\npath = \"../base\"\n",
        );
        write(
            &dir.join("app/ambalang.toml"),
            "[proyek]\njeneng = \"app\"\nversi = \"0.1.0\"\n\n[dependensi.mid]\npath = \"../mid\"\nversi = \"^0.1.0\"\n",
        );
        let lock = resolve(&dir.join("app/ambalang.toml")).unwrap();
        assert_eq!(lock.packages.len(), 2);
        assert_eq!(lock.packages["base"].version, "1.2.3");
        assert_eq!(lock.packages["mid"].dependencies, vec!["base"]);

        let bad = dir.join("app/ambalang.toml");
        write(
            &bad,
            "[proyek]\njeneng = \"app\"\nversi = \"0.1.0\"\n\n[dependensi.mid]\npath = \"../mid\"\nversi = \"^9.0.0\"\n",
        );
        let error = resolve(&bad).unwrap_err();
        assert!(error.contains("ora cocog"), "{error}");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn resolver_rejects_cycles_and_duplicate_names() {
        let dir = temp_dir("cycle");
        write(
            &dir.join("a/ambalang.toml"),
            "[proyek]\njeneng = \"a\"\nversi = \"0.1.0\"\n\n[dependensi.b]\npath = \"../b\"\n",
        );
        write(
            &dir.join("b/ambalang.toml"),
            "[proyek]\njeneng = \"b\"\nversi = \"0.1.0\"\n\n[dependensi.a]\npath = \"../a\"\n",
        );
        let error = resolve(&dir.join("a/ambalang.toml")).unwrap_err();
        assert!(error.contains("siklus"), "{error}");
        let _ = fs::remove_dir_all(dir);

        let dir = temp_dir("duplicate");
        write(
            &dir.join("one/ambalang.toml"),
            "[proyek]\njeneng = \"same\"\nversi = \"0.1.0\"\n",
        );
        write(
            &dir.join("two/ambalang.toml"),
            "[proyek]\njeneng = \"same\"\nversi = \"0.1.0\"\n",
        );
        write(
            &dir.join("app/ambalang.toml"),
            "[proyek]\njeneng = \"app\"\nversi = \"0.1.0\"\n\n[dependensi.one]\npath = \"../one\"\n\n[dependensi.two]\npath = \"../two\"\n",
        );
        let error = resolve(&dir.join("app/ambalang.toml")).unwrap_err();
        assert!(error.contains("dobel"), "{error}");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn semver_constraints_cover_caret_tilde_and_comparison() {
        assert!(satisfies("1.2.3", "^1.0.0"));
        assert!(!satisfies("2.0.0", "^1.0.0"));
        assert!(satisfies("0.1.5", "^0.1.0"));
        assert!(!satisfies("0.2.0", "^0.1.0"));
        assert!(satisfies("1.2.9", "~1.2.3"));
        assert!(!satisfies("1.3.0", "~1.2.3"));
        assert!(satisfies("2.0.0", ">=1.2.3 <3.0.0"));
    }

    #[test]
    fn manifest_edits_preserve_comments_and_remove_only_the_branch() {
        let text = "# komentar\n[proyek]\njeneng = \"app\"\n\n[dependensi.old]\npath = \"../old\" # jejer\n\n[dependensi.keep]\npath = \"../keep\"\n";
        let added = add_dependency_text(text, "geo", "../geo", Some("^0.1.0"));
        assert!(added.contains("# komentar"));
        assert!(added.contains("[dependensi.geo]\npath = \"../geo\"\nversi = \"^0.1.0\""));
        let removed = remove_dependency_text(&added, "old").unwrap();
        assert!(!removed.contains("dependensi.old"));
        assert!(removed.contains("[dependensi.keep]"));
        assert!(removed.contains("[dependensi.geo]"));
    }

    #[test]
    fn lockfile_round_trips_relative_paths() {
        let dir = temp_dir("lock");
        write(
            &dir.join("lib/ambalang.toml"),
            "[proyek]\njeneng = \"lib\"\nversi = \"0.3.0\"\n",
        );
        write(
            &dir.join("app/ambalang.toml"),
            "[proyek]\njeneng = \"app\"\nversi = \"0.1.0\"\n\n[dependensi.lib]\npath = \"../lib\"\n",
        );
        let lock = resolve(&dir.join("app/ambalang.toml")).unwrap();
        let lock_path = write_lock(&dir.join("app/ambalang.toml"), &lock).unwrap();
        let text = fs::read_to_string(&lock_path).unwrap();
        assert!(text.contains("path = \"../lib\""));
        let read = read_lock(&dir.join("app/ambalang.toml")).unwrap().unwrap();
        assert_eq!(read.packages["lib"].version, "0.3.0");
        assert_eq!(read.packages["lib"].root, dir.join("lib"));
        let _ = fs::remove_dir_all(dir);
    }
}
