//! Katalog sintaks deklaratif saka cabang TOML ing `sintaks/`.
//!
//! Berkas TOML disematake dening `build.rs`; engine mung maca data, dene
//! grammar lan codegen tetep ana ing Rust.

use std::collections::HashMap;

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

pub fn kabeh() -> Vec<Entri> {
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

pub fn golek(nama: &str) -> Option<Entri> {
    kabeh().into_iter().find(|e| e.nama == nama)
}
