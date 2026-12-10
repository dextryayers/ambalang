//! Katalog sintaks deklaratif saka cabang TOML ing `sintaks/`.
//!
//! Berkas TOML disematake dening `build.rs`; engine mung maca data, dene
//! grammar lan codegen tetep ana ing Rust.

use std::collections::HashMap;
use std::sync::OnceLock;

include!(concat!(env!("OUT_DIR"), "/sintaks_data.rs"));

#[derive(Clone, Debug)]
pub struct Entri {
    pub path: String,
    pub nama: String,
    pub kategori: String,
    pub jenis: String,
    pub status: String,
    pub fungsi: String,
    pub conto: String,
    pub kanonik: Option<String>,
}

fn parse(text: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            let value = value.trim().trim_matches('"').replace("\\\"", "\"");
            out.insert(key.trim().to_string(), value);
        }
    }
    out
}

fn bangun() -> Vec<Entri> {
    SINTAKS_DATA
        .iter()
        .map(|(path, text)| {
            let m = parse(text);
            Entri {
                path: path.to_string(),
                nama: m.get("nama").cloned().unwrap_or_default(),
                kategori: m.get("kategori").cloned().unwrap_or_default(),
                jenis: m.get("jenis").cloned().unwrap_or_default(),
                status: m.get("status").cloned().unwrap_or_default(),
                fungsi: m.get("fungsi").cloned().unwrap_or_default(),
                conto: m.get("conto").cloned().unwrap_or_default(),
                kanonik: m.get("kanonik").cloned(),
            }
        })
        .collect()
}

static ENTRI: OnceLock<Vec<Entri>> = OnceLock::new();

fn kabeh_ref() -> &'static [Entri] {
    ENTRI.get_or_init(bangun)
}

pub fn kabeh() -> &'static [Entri] {
    kabeh_ref()
}

pub fn golek(nama: &str) -> Option<Entri> {
    kabeh_ref().iter().find(|e| e.nama == nama).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_parsed_once() {
        let first = kabeh().as_ptr();
        let second = kabeh().as_ptr();
        assert_eq!(first, second);
        assert!(kabeh().len() >= 100);
        assert!(golek("muwani").is_some());
    }
}
