use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_ambalang"))
}

#[test]
fn cli_help_and_version_are_discoverable() {
    let out = cli().arg("help").output().expect("help");
    assert!(out.status.success());
    let help = String::from_utf8_lossy(&out.stdout);
    for command in ["run", "build", "check", "emit-c", "emit-wgsl", "version", "help"] {
        assert!(help.contains(command), "bantuan ora nyebut '{command}':\n{help}");
    }

    let out = cli().output().expect("tanpa argumen");
    assert!(out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("PANGUUNAAN"),
        "tanpa argumen kudu nuduhake bantuan"
    );

    let out = cli().arg("version").output().expect("version");
    assert!(out.status.success());
    let version = String::from_utf8_lossy(&out.stdout);
    assert!(version.starts_with("ambalang "), "versi ora dikenali: {version}");
    assert!(
        version.contains(env!("CARGO_PKG_VERSION")),
        "versi ora cocog karo Cargo.toml: {version}"
    );
}

#[test]
fn cli_rejects_unknown_commands_with_a_hint() {
    let out = cli().arg("dudu-printah").output().expect("printah");
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("dudu-printah"), "{err}");
    assert!(err.contains("ambalang help"), "{err}");
}

#[test]
fn install_scripts_are_posix_shell() {
    for script in ["install.sh", "uninstall.sh"] {
        let path = root().join(script);
        let text = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("baca {script}"));
        assert!(text.starts_with("#!/bin/sh"), "{script} kudu POSIX sh");
        assert!(text.contains("ambalang"), "{script} kudu nyebut ambalang");
    }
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
