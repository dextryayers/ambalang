use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_ambalang")
}

fn source_file(source: &str) -> PathBuf {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("ambalang-it-{}-{}", std::process::id(), n));
    std::fs::create_dir_all(&dir).expect("mkdir");
    let path = dir.join("program.amb");
    std::fs::write(&path, source).expect("tulis sumber");
    path
}

fn run(source: &str) -> (bool, String, String) {
    let path = source_file(source);
    let out = Command::new(bin())
        .arg("run")
        .arg(&path)
        .output()
        .expect("jalankan ambalang");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn ok(source: &str) -> String {
    let (success, stdout, stderr) = run(source);
    assert!(success, "program gagal:\n{stderr}");
    stdout
}

fn fail(source: &str) -> String {
    let (success, _stdout, stderr) = run(source);
    assert!(!success, "program kudune gagal");
    stderr
}

#[test]
fn inference_locks_variable_type() {
    let err = fail("muwani umur = 20;\numur = \"a\";\n");
    assert!(err.contains("kudu angka"), "{err}");
}

#[test]
fn annotation_is_checked() {
    let err = fail("muwani umur: angka = \"a\";\n");
    assert!(err.contains("kudu angka"), "{err}");
}

#[test]
fn function_arguments_are_checked() {
    let err = fail(
        "gawe pinggih(n: angka): angka { balek n * 2; }\nomong(pinggih(\"a\"));\n",
    );
    assert!(err.contains("kudu angka"), "{err}");
}

#[test]
fn builtin_names_are_free_variable_names() {
    let out = ok(
        "muwani dawa = 3;\nmuwani angka = 7;\nomong(dawa + angka);\n",
    );
    assert_eq!(out.trim(), "10");
}

#[test]
fn user_function_shadows_builtin() {
    let out = ok(
        "gawe dawa(x: angka): angka { balek x + 10; }\nomong(dawa(5));\n",
    );
    assert_eq!(out.trim(), "15");
}

#[test]
fn variable_shadowing_builtin_is_not_callable() {
    let err = fail("muwani omong = 5;\nomong(1);\n");
    assert!(err.contains("dudu fungsi"), "{err}");
}

#[test]
fn mutable_borrow_is_exclusive() {
    let err = fail(
        "muwani x = 1;\nmuwani p = pinjam muwani x;\nx = 2;\n",
    );
    assert!(err.contains("dipinjam"), "{err}");
}

#[test]
fn immutable_borrow_cannot_write() {
    let err = fail(
        "muwani x = 1;\nmuwani p = pinjam x;\ntulis(p, 2);\n",
    );
    assert!(err.contains("ora kena nulis"), "{err}");
}

#[test]
fn raw_pointer_needs_baku() {
    let err = fail("muwani x = 1;\nmuwani p = alamat x;\n");
    assert!(err.contains("blok baku"), "{err}");
}

#[test]
fn baku_allows_raw_pointer_roundtrip() {
    let out = ok(
        "muwani x = 1;\nbaku {\n    muwani p = alamat x;\n    tulis(p, 2);\n    omong(referensi p);\n}\nomong(x);\n",
    );
    assert_eq!(out.trim(), "2\n2");
}

#[test]
fn lekora_is_unambiguous() {
    let out = ok(
        "muwani x = 2;\nnek x == 1 { omong(\"siji\"); } lekora x == 2 { omong(\"loro\"); } nekora { omong(\"liya\"); }\n",
    );
    assert_eq!(out.trim(), "loro");
}

#[test]
fn hyphenated_else_is_rejected() {
    let err = fail("nek iyo { } lek-ora { }\n");
    assert!(!err.is_empty());
}

#[test]
fn wgsl_backend_emits_compute_entry() {
    let path = source_file("gawe tambah(a: angka, b: angka): angka {\n    balek a + b;\n}\n");
    let out = Command::new(bin())
        .arg("emit-wgsl")
        .arg(&path)
        .output()
        .expect("emit-wgsl");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let wgsl = String::from_utf8_lossy(&out.stdout);
    assert!(wgsl.contains("@compute @workgroup_size(1)"), "{wgsl}");
    assert!(wgsl.contains("fn ambalang_tambah(v_a: i32, v_b: i32) -> i32"), "{wgsl}");
}

#[test]
fn wgsl_golden_example_is_current() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let source = root.join("examples/12_wgsl.amb");
    let golden = root.join("examples/12_wgsl.wgsl");
    let out = Command::new(bin())
        .arg("emit-wgsl")
        .arg(&source)
        .output()
        .expect("emit-wgsl");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let actual = String::from_utf8_lossy(&out.stdout);
    let expected = std::fs::read_to_string(&golden).expect("baca golden WGSL");
    assert_eq!(
        actual, expected,
        "keluaran WGSL berubah; perbarui examples/12_wgsl.wgsl"
    );
}

#[test]
fn wgsl_backend_rejects_non_numeric() {
    let path = source_file("gawe salam(n: teks): teks {\n    balek n;\n}\n");
    let out = Command::new(bin())
        .arg("emit-wgsl")
        .arg(&path)
        .output()
        .expect("emit-wgsl");
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("WGSL"), "{err}");
}
