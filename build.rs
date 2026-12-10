use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Menyusun amalgamasi runtime dari modul C/H.
///
/// Sumber runtime tetap terpisah per tanggung jawab, tetapi compiler
/// menyematkan satu berkas C mandiri ke keluaran. Ini menjaga `emit-c`
/// tetap self-contained tanpa menduplikasi kode di repositori.
fn main() {
    println!("cargo:rerun-if-changed=runtime");

    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let include_root = manifest.join("runtime/include");
    let src_root = manifest.join("runtime/src");
    let mut out = String::new();
    let mut seen = HashSet::new();

    expand(
        &include_root.join("ambalang/runtime.h"),
        &include_root,
        &mut out,
        &mut seen,
    )
    .expect("gagal menyusun header runtime");

    for module in [
        "platform.c",
        "value.c",
        "error.c",
        "function.c",
        "string.c",
        "debug.c",
        "array.c",
        "convert.c",
        "operator.c",
        "io.c",
        "pointer.c",
        "async.c",
        "object.c",
        "numeric.c",
        "text.c",
        "collection.c",
        "file.c",
        "env.c",
        "system.c",
        "python.c",
    ] {
        let path = src_root.join(module);
        let text = fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("gagal membaca {}: {e}", path.display()));
        out.push_str(&text);
        if !out.ends_with('\n') {
            out.push('\n');
        }
    }

    let dest = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR")).join("runtime_amalgam.c");
    fs::write(&dest, out).expect("gagal menulis amalgamasi runtime");

    generate_std_registry(&manifest);
    generate_sintaks_registry(&manifest);
}

/// Sematkan kabeh cabang sintaks TOML supaya CLI bisa nampilake katalog tanpa
/// gumantung ing direktori kerja utawa instalasi.
fn generate_sintaks_registry(manifest: &Path) {
    println!("cargo:rerun-if-changed=sintaks");
    let root = manifest.join("sintaks");
    let mut paths = Vec::new();
    collect_files(&root, &root, "toml", &mut paths);
    paths.sort();

    let mut out = String::from("pub const SINTAKS_DATA: &[(&str, &str)] = &[\n");
    for path in &paths {
        out.push_str(&format!(
            "    (\"{path}\", include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/sintaks/{path}\"))),\n"
        ));
    }
    out.push_str("];\n");

    let dest = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR")).join("sintaks_data.rs");
    fs::write(&dest, out).expect("gagal menulis registri sintaks");
}

/// Memindai `std/**/*.amb` dan menghasilkan daftar modul yang ditanam.
///
/// Registri manual tidak lagi diperlukan: modul anyar cukup ditambahake
/// menyang direktori `std/` lan langsung kasedhiya kanggo `impor`/`gawe`.
fn generate_std_registry(manifest: &Path) {
    println!("cargo:rerun-if-changed=std");
    let std_root = manifest.join("std");
    let mut paths = Vec::new();
    collect_std_modules(&std_root, &std_root, &mut paths);
    paths.sort();

    let mut out = String::from("pub const MODULES: &[StdModule] = &[\n");
    for path in &paths {
        out.push_str(&format!(
            "    StdModule {{ path: \"{path}\", source: include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/std/{path}\")) }},\n"
        ));
    }
    out.push_str("];\n");

    let dest = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR")).join("std_modules.rs");
    fs::write(&dest, out).expect("gagal menulis registri std");
}

fn collect_files(root: &Path, dir: &Path, ext: &str, out: &mut Vec<String>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("gagal membaca {}: {e}", dir.display()));
    for entry in entries {
        let entry = entry.expect("entry");
        let path = entry.path();
        if path.is_dir() {
            collect_files(root, &path, ext, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some(ext) {
            let rel = path
                .strip_prefix(root)
                .expect("path relatif")
                .to_string_lossy()
                .replace('\\', "/");
            out.push(rel);
        }
    }
}

fn collect_std_modules(root: &Path, dir: &Path, out: &mut Vec<String>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("gagal membaca {}: {e}", dir.display()));
    for entry in entries {
        let entry = entry.expect("entry std");
        let path = entry.path();
        if path.is_dir() {
            collect_std_modules(root, &path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("amb") {
            let rel = path
                .strip_prefix(root)
                .expect("path std relatif")
                .to_string_lossy()
                .replace('\\', "/");
            out.push(rel);
        }
    }
}

fn expand(
    path: &Path,
    include_root: &Path,
    out: &mut String,
    seen: &mut HashSet<PathBuf>,
) -> std::io::Result<()> {
    let canon = fs::canonicalize(path)?;
    if !seen.insert(canon.clone()) {
        return Ok(());
    }
    let text = fs::read_to_string(&canon)?;
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("#include \"") {
            if let Some(name) = rest.strip_suffix('"') {
                expand(&include_root.join(name), include_root, out, seen)?;
                continue;
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    Ok(())
}
