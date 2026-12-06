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

macro_rules! std_modules {
    ($($path:literal),* $(,)?) => {
        pub const MODULES: &[StdModule] = &[
            $(StdModule {
                path: $path,
                source: include_str!(concat!("../std/", $path)),
            }),*
        ];
    };
}

std_modules! {
    "core/types.amb",
    "core/conversion.amb",
    "core/option.amb",
    "core/result.amb",
    "text.amb",
    "text/template.amb",
    "math/basic.amb",
    "math/random.amb",
    "math/vector.amb",
    "math/matrix.amb",
    "math/geometry.amb",
    "math/stats.amb",
    "collections/array.amb",
    "collections/map.amb",
    "collections/set.amb",
    "collections/stack.amb",
    "collections/queue.amb",
    "collections/heap.amb",
    "collections/lru.amb",
    "collections/graph.amb",
    "collections/bitset.amb",
    "math/fraction.amb",
    "math/complex.amb",
    "math/number_theory.amb",
    "math/interpolasi.amb",
    "algo/urut.amb",
    "algo/golek.amb",
    "algo/dinamis.amb",
    "algo/kompresi.amb",
    "algo/regex_lite.amb",
    "algo/sudoku.amb",
    "text/slug.amb",
    "text/markdown.amb",
    "text/wrap.amb",
    "text/format.amb",
    "text/roman.amb",
    "crypto/caesar.amb",
    "collections/trie.amb",
    "collections/disjoint_set.amb",
    "collections/ring.amb",
    "net/ip.amb",
    "encoding/base32.amb",
    "encoding/varint.amb",
    "otomatisasi.amb",
    "encoding/hex.amb",
    "net/url.amb",
    "validasi.amb",
    "iter.amb",
    "io/console.amb",
    "io/file.amb",
    "io/path.amb",
    "hash.amb",
    "base64.amb",
    "csv.amb",
    "json.amb",
    "datetime.amb",
    "uuid.amb",
    "sort.amb",
    "log.amb",
    "test.amb",
    "system/environment.amb",
}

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
    let key = normalize(path);
    let key = key.to_string_lossy().replace('\\', "/");
    MODULES
        .iter()
        .find(|m| m.path == key)
        .map(|m| m.source)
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
