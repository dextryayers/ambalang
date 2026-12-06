use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn textmate_grammar_matches_the_language() {
    let grammar = std::fs::read_to_string(
        root().join("grammars/ambalang/syntaxes/ambalang.tmLanguage.json"),
    )
    .expect("baca grammar");
    assert!(grammar.contains("\"name\": \"Ambalang\""));
    assert!(grammar.contains("\"scopeName\": \"source.ambalang\""));
    assert!(grammar.contains("\"fileTypes\": [\"amb\"]"));
    assert!(grammar.contains("lekora"));
    assert!(grammar.contains("pilihan"));
    assert!(grammar.contains("omong"));
    assert!(grammar.contains("pinjaman"));
    assert!(!grammar.contains("lek-ora"), "grammar ora kena mulangake sintaks ambigu");
}

#[test]
fn grammar_package_declares_the_scope() {
    let package = std::fs::read_to_string(root().join("grammars/ambalang/package.json"))
        .expect("baca package.json");
    assert!(package.contains("\"license\": \"MIT\""));
    assert!(package.contains("\"scopeName\": \"source.ambalang\""));
    assert!(package.contains("syntaxes/ambalang.tmLanguage.json"));
}

#[test]
fn linguist_entry_uses_sea_blue() {
    let entry = std::fs::read_to_string(root().join("contrib/linguist/Ambalang.yml"))
        .expect("baca entry Linguist");
    assert!(entry.contains("Ambalang:"));
    assert!(entry.contains("type: programming"));
    assert!(entry.contains("color: \"#0B6E8A\""));
    assert!(entry.contains("- \".amb\""));
    assert!(entry.contains("tm_scope: source.ambalang"));
    assert!(!entry.contains("language_id"), "language_id digawe dening script/update-ids");
}

#[test]
fn linguist_samples_exist_and_are_licensed_as_mit() {
    let dir = root().join("contrib/linguist/samples/Ambalang");
    let mut count = 0;
    for entry in std::fs::read_dir(&dir).expect("baca samples") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) == Some("amb") {
            let text = std::fs::read_to_string(&path).expect("baca sample");
            assert!(text.contains("paket "), "sample {} kudu kode nyata", path.display());
            count += 1;
        }
    }
    assert!(count >= 2, "butuh paling ora 2 sample .amb");
    let guide = std::fs::read_to_string(root().join("contrib/linguist/README.md"))
        .expect("baca panduan Linguist");
    assert!(guide.contains("MIT"));
}
