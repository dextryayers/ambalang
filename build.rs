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
        "string.c",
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
