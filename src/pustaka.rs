//! Registry standard library Ambalang.
//!
//! Modul `std/` ditanam ke binary lewat `include_str!`, jadi `impor
//! "std/jalur/modul.amb"` tetap bekerja tanpa bergantung pada direktori kerja
//! atau lokasi instalasi. Berkas aslinya tetap ada di repositori agar bisa
//! dibaca, diubah, dan diuji seperti kode Ambalang biasa.

use std::path::{Component, Path, PathBuf};

pub struct StdModule {
    pub path: &'static str,
    pub source: &'static str,
}

// Daftar modul digenerate dening build.rs saka direktori std/.
include!(concat!(env!("OUT_DIR"), "/std_modules.rs"));

/// Normalisasi jalur secara leksikal: tanpa filesystem, tanpa `./`, dan
/// menyelesaikan `..` relatif terhadap komponen sebelumnya.
pub fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

pub fn source_for(path: &Path) -> Option<&'static str> {
    fn cari(key: &str) -> Option<&'static str> {
        MODULES
            .binary_search_by(|m| m.path.cmp(key))
            .ok()
            .map(|idx| MODULES[idx].source)
    }

    let key = normalize(path);
    let key = key.to_string_lossy().replace('\\', "/");
    if let Some(source) = cari(&key) {
        return Some(source);
    }
    // Impor ditulis "std/...", nanging registri nyimpen path relatif marang
    // std/. Uga nrima path absolut sing ngandhut komponen std/.
    let parts: Vec<&str> = key.split('/').filter(|p| !p.is_empty()).collect();
    let pos = parts.iter().rposition(|p| *p == "std")?;
    if pos + 1 >= parts.len() {
        return None;
    }
    cari(&parts[pos + 1..].join("/"))
}

/// Apakah impor ini menunjuk ke namespace standard library.
pub fn looks_like_std(raw: &str) -> bool {
    let p = raw.replace('\\', "/");
    let p = p.strip_prefix("./").unwrap_or(&p);
    p == "std" || p.starts_with("std/")
}

/// Jalur virtual yang dipakai bila impor `std/...` tidak ditemukan di disk.
pub fn virtual_import_path(raw: &str) -> PathBuf {
    let mut p = PathBuf::from(raw.replace('\\', "/"));
    if p.extension().is_none() {
        p.set_extension("amb");
    }
    normalize(&p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn std_prefix_is_accepted_from_any_base() {
        assert!(source_for(Path::new("math/basic.amb")).is_some());
        assert!(source_for(Path::new("std/math/basic.amb")).is_some());
        assert!(source_for(Path::new("/tmp/proyek/std/math/basic.amb")).is_some());
        assert!(source_for(Path::new("std/math/ora_ana.amb")).is_none());
    }

    #[test]
    fn std_modules_are_sorted_for_binary_search() {
        let mut sorted: Vec<&str> = MODULES.iter().map(|m| m.path).collect();
        sorted.sort_unstable();
        let actual: Vec<&str> = MODULES.iter().map(|m| m.path).collect();
        assert_eq!(actual, sorted, "MODULES kudu urut supaya binary_search bener");
    }

    #[test]
    fn all_std_modules_are_unique_and_reachable() {
        let mut seen = std::collections::HashSet::new();
        for m in MODULES {
            assert!(seen.insert(m.path), "modul dobel: {}", m.path);
            assert!(
                source_for(Path::new(m.path)).is_some(),
                "modul ora bisa ditemokake: {}",
                m.path
            );
        }
    }

    #[test]
    fn normalizes_relative_paths() {
        assert_eq!(
            normalize(Path::new("./std/./math/../text.amb")),
            PathBuf::from("std/text.amb")
        );
    }
}
