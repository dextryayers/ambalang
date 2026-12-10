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
        // Aja ngandelake cwd repositori: std/ kudu ditemokake saka registri
        // sing ditanam, dudu saka direktori kerja.
        .current_dir(path.parent().expect("direktori sumber"))
        .output()
        .expect("jalankan ambalang");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn run_with_args(source: &str, args: &[&str]) -> (bool, String, String) {
    let path = source_file(source);
    let mut cmd = Command::new(bin());
    cmd.current_dir(path.parent().expect("direktori sumber"));
    cmd.arg("run").arg(&path).arg("--");
    for arg in args {
        cmd.arg(arg);
    }
    let out = cmd.output().expect("jalankan ambalang");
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
fn ternary_expression_chooses_a_branch() {
    let out = ok(
        r#"muwani x = 5;
omong(nek x > 3 { "gedhe" } nekora { "cilik" });
omong(nek ora { 1 } nekora { 2 });
omong(1 + nek iyo { 1 } nekora { 0 });
"#,
    );
    assert_eq!(out, "gedhe\n2\n2\n");
}

#[test]
fn ternary_condition_must_be_boolean() {
    let err = fail("omong(nek 1 { 2 } nekora { 3 });");
    assert!(err.contains("syarat ternary kudu logika"), "{err}");
}

#[test]
fn comprehension_builds_arrays_and_objects() {
    let out = ok(
        r#"muwani xs = [1, 2, 3, 4, 5];
omong(gabung([x * 2 coli x ing xs], ","));
omong(gabung([x coli x ing xs nek x % 2 == 0], ","));
muwani o = {a: 1, b: 2};
omong(gabung([k + "=" + v coli k, v ing o], ","));
muwani kuadrat = {k: v * v coli k, v ing o};
omong(kuadrat["b"]);
"#,
    );
    assert_eq!(out, "2,4,6,8,10\n2,4\na=1,b=2\n4\n");
}

#[test]
fn comprehension_guard_must_be_boolean() {
    let err = fail("muwani xs = [1 coli x ing [1] nek 1];");
    assert!(err.contains("guard komprehensi kudu logika"), "{err}");
}

#[test]
fn with_statement_enters_and_exits_scope() {
    let out = ok(
        r#"golongan Sumber {
    umum muwani jeneng: teks = "";
    umum gawe anyar(j: teks) { iki.jeneng = j }
    umum gawe mlebu() { omong("buka " + iki.jeneng) }
    umum gawe metu() { omong("tutup " + iki.jeneng) }
}
nganggo s = anyar Sumber("db") {
    omong("nganggo " + s.jeneng)
}
coba {
    nganggo t = anyar Sumber("file") {
        ambyar("rusak")
    }
} tangkep e {
    omong("ketangkep: " + e)
}
"#,
    );
    assert_eq!(
        out,
        "buka db\nnganggo db\ntutup db\nbuka file\ntutup file\nketangkep: rusak\n"
    );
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
fn wgsl_backend_supports_numeric_ternary() {
    let path = source_file(
        "gawe pilih(a: angka, b: angka): angka {\n    balek nek a > b { a } nekora { b };\n}\n",
    );
    let out = Command::new(bin())
        .arg("emit-wgsl")
        .arg(&path)
        .output()
        .expect("emit-wgsl");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let wgsl = String::from_utf8_lossy(&out.stdout);
    assert!(wgsl.contains("select("), "{wgsl}");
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

#[test]
fn standard_library_text_math_and_collections() {
    let out = ok(
        r#"omong(gedhe("amba"));
omong(cilik("AMBA"));
omong(trim("  x  "));
omong(pecah("a,b,c", ","));
omong(gabung(["a", "b"], "-"));
omong(ganti("a-b-a", "a", "x"));
omong(golek("ambalang", "lang"));
omong(wiwiti("ambalang", "amba"));
omong(pungkasan("ambalang", "lang"));
omong(angka_dari("42") + 1);
omong(desimal_dari("2.5") + 0.5);
omong(akar(9.0));
omong(mutlak(-7));
omong(lantai(3.9));
omong(langit(3.1));
omong(bulat(3.6));
omong(min(3, 7));
omong(maks(3.0, 7));
omong(sin(0.0));
omong(cos(0.0));
omong(log(1.0));
omong(exp(0.0));
muwani xs = [3, 1, 2];
omong(urut(xs));
omong(balik(xs));
omong(indeks(xs, 2));
muwani o = {a: 1, b: 2};
omong(ana_kunci(o, "a"));
omong(jupuk(o, "b"));
omong(buang_kunci(o, "a"));
omong(o);
"#,
    );
    assert_eq!(
        out,
        "AMBA\namba\nx\n[a, b, c]\na-b\nx-b-x\n4\niyo\niyo\n43\n3.0\n3.0\n7\n3\n4\n4\n3\n7.0\n0.0\n1.0\n0.0\n1.0\n[1, 2, 3]\n[3, 2, 1]\n1\niyo\n2\niyo\n{b: 2}\n"
    );
}

#[test]
fn time_and_random_are_usable() {
    let out = ok(
        "muwani r = acak();\nomong(r >= 0.0 && r < 1.0);\nmuwani q = acak_rentang(1, 10);\nomong(q >= 1 && q < 10);\nomong(wektu() > 0);\nomong(wektu_mili() > 0);\n",
    );
    assert_eq!(out, "iyo\niyo\niyo\niyo\n");
}

#[test]
fn environment_and_arguments() {
    let out = ok(
        "omong(set_env(\"AMBALANG_TEST_ENV\", \"yes\"));\nomong(env(\"AMBALANG_TEST_ENV\"));\nomong(dawa(direktori_kerja()) > 0);\n",
    );
    assert_eq!(out, "iyo\nyes\niyo\n");
}

#[test]
fn file_io_uses_program_arguments() {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let data = std::env::temp_dir().join(format!(
        "ambalang-data-{}-{}.txt",
        std::process::id(),
        n
    ));
    let data_s = data.to_string_lossy().to_string();
    let source = "muwani path = argumen()[0];\ntulis_berkas(path, \"isi saka ambalang\");\nomong(ana_berkas(path));\nomong(waca_berkas(path));\nomong(busak_berkas(path));\nomong(ana_berkas(path));\n";
    let (success, stdout, stderr) = run_with_args(source, &[&data_s]);
    assert!(success, "program gagal:\n{stderr}");
    assert_eq!(stdout, "iyo\nisi saka ambalang\niyo\nora\n");
    assert!(!data.exists());
}

#[test]
fn embedded_stdlib_resolves_without_filesystem() {
    let out = ok(
        r#"gawe "std/math/basic.amb" minangka m;
gawe "std/collections/array.amb" minangka a;
gawe "std/base64.amb" minangka b;
gawe "std/json.amb" minangka j;
omong(m.gcd(12, 18));
omong(a.unik([1, 2, 1]));
omong(b.decode(b.encode("ambalang")));
omong(j.stringify(j.parse("{\"x\":1}")));
"#,
    );
    assert_eq!(out, "6\n[1, 2]\nambalang\n{\"x\":1}\n");
}

#[test]
fn stdlib_option_result_and_classes() {
    let out = ok(
        r#"gawe "std/core/option.amb" minangka opt;
gawe "std/core/result.amb" minangka res;
gawe "std/collections/set.amb" minangka set;
muwani o = opt.saka(5);
omong(o.ana());
omong(o.jupuk(0));
muwani k = opt.kosong_opsi();
omong(k.ana());
omong(k.jupuk(9));
muwani r = res.gagal("rusak");
omong(r.iso());
omong(r.kesalahan());
omong(r.jupuk(7));
muwani s = anyar set.Himpunan();
s.tambah("a");
omong(s.ana("a"));
omong(s.ukuran());
"#,
    );
    assert_eq!(out, "iyo\n5\nora\n9\nora\nrusak\n7\niyo\n1\n");
}

#[test]
fn stdlib_test_module_counts_assertions() {
    let out = ok(
        r#"gawe "std/test.amb" minangka tst;
tst.padha(1 + 1, 2, "penjumlahan");
tst.bener(iyo, "bener");
tst.salah(ora, "salah");
omong(tst.ringkesan());
"#,
    );
    assert_eq!(out, "lulus=3 gagal=0\n0\n");
}

#[test]
fn stdlib_example_runs() {
    let source = std::fs::read_to_string(format!(
        "{}/examples/14_std.amb",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("baca contoh std");
    let out = ok(&source);
    assert!(out.contains("-- rampung"), "{out}");
    assert!(out.contains("[[1, 3], [2, 4]]"), "{out}");
    assert!(out.contains("1970-01-01 00:00:00"), "{out}");
}

#[test]
fn borrowing_field_and_index_targets_the_cell() {
    let out = ok(
        "muwani o = {x: 1};\n{\n    muwani p = pinjam o.x;\n    omong(referensi p);\n}\nmuwani xs = [1, 2];\n{\n    muwani q = pinjam muwani xs[0];\n    tulis(q, 9);\n}\nomong(xs[0]);\n",
    );
    assert_eq!(out, "1\n9\n");
}

#[test]
fn linguist_samples_compile() {
    let dir = format!("{}/contrib/linguist/samples/Ambalang", env!("CARGO_MANIFEST_DIR"));
    for entry in std::fs::read_dir(&dir).expect("baca samples") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) == Some("amb") {
            let source = std::fs::read_to_string(&path).expect("baca sample");
            let (success, _stdout, stderr) = run(&source);
            assert!(success, "sample {} gagal:\n{}", path.display(), stderr);
        }
    }
}

#[test]
fn default_and_variadic_parameters() {
    let out = ok(
        r#"gawe tambah(a: angka, b: angka = 10): angka {
    balek a + b;
}
omong(tambah(5));
omong(tambah(5, 1));

gawe turunan_param(a: angka, b: angka = a + 1): angka {
    balek b;
}
omong(turunan_param(4));

gawe jumlah(...xs: angka): angka {
    muwani total = 0;
    coli x ing xs {
        total += x;
    }
    balek total;
}
omong(jumlah());
omong(jumlah(1, 2, 3));

golongan K {
    umum gawe f(a: angka, b: angka = 2): angka {
        balek a + b;
    }
    umum gawe g(...xs: angka): angka {
        balek dawa(xs);
    }
}
muwani k = anyar K();
omong(k.f(3));
omong(k.g(1, 2, 3));
"#,
    );
    assert_eq!(out, "15\n6\n5\n0\n6\n5\n3\n");
}

#[test]
fn parameter_rules_are_enforced() {
    let err = fail("gawe f(a: angka = 1, b: angka) { }\n");
    assert!(err.contains("sawise parameter default"), "{err}");
    let err = fail("gawe f(...xs: angka, b: angka) { }\n");
    assert!(err.contains("variadic kudu dadi pungkasan"), "{err}");
    let err = fail("gawe f(...xs: angka) { }\nf(1, \"a\");\n");
    assert!(err.contains("kudu angka"), "{err}");
}

#[test]
fn match_binds_values_and_checks_guards() {
    let out = ok(
        r#"gawe tilik(x) {
    cocok x {
        nalika [a, b] {
            balek "loro: " + a + ", " + b;
        }
        nalika {jeneng: j, umur: u} {
            balek j + "=" + u;
        }
        nalika n nek n > 10 {
            balek "gedhe " + n;
        }
        nalika n {
            balek "kecil " + n;
        }
    }
}
omong(tilik([1, 2]));
omong(tilik({jeneng: "Amba", umur: 3}));
omong(tilik(20));
omong(tilik(4));
"#,
    );
    assert_eq!(out, "loro: 1, 2\nAmba=3\ngedhe 20\nkecil 4\n");
}

#[test]
fn match_binding_with_alternatives_is_rejected() {
    let err = fail("cocok 1 { nalika 1, n { omong(n); } }\n");
    assert!(err.contains("ikatan mung kena siji"), "{err}");
}

#[test]
fn labeled_loops_jump_to_the_named_loop() {
    let out = ok(
        r#"muwani hasil = [];
luar: coli i ing 0..3 {
    dalam: coli j ing 0..3 {
        nek j == 1 {
            skip ing dalam;
        }
        nek i == 2 {
            mandek ing luar;
        }
        dorong(hasil, [i, j]);
    }
}
omong(hasil);

luar2: muter iyo {
    muter iyo {
        mandek ing luar2;
    }
}
omong("rampung");
"#,
    );
    assert_eq!(out, "[[0, 0], [0, 2], [1, 0], [1, 2]]\nrampung\n");
}

#[test]
fn label_must_name_a_loop() {
    let err = fail("luar: omong(1);\n");
    assert!(err.contains("label mung kena"), "{err}");
    let err = fail("luar: muter iyo { mandek ing oraana; }\n");
    assert!(err.contains("ora ana puteran"), "{err}");
}

#[test]
fn enums_are_nominal_and_matchable() {
    let out = ok(
        r#"pilihan Warna { Abang, Ijo, Biru }
muwani w: Warna = Warna.Ijo;
omong(w == Warna.Ijo);
cocok w {
    nalika Warna.Abang { omong("abang"); }
    nalika Warna.Ijo { omong("ijo"); }
    nekora { omong("liya"); }
}
gawe kode(w: Warna): teks {
    cocok w {
        nalika Warna.Abang { balek "A"; }
        nalika Warna.Ijo { balek "I"; }
        nekora { balek "B"; }
    }
}
omong(kode(w));
muwani d: Warna;
omong(d == Warna.Abang);
"#,
    );
    assert_eq!(out, "iyo\nijo\nI\niyo\n");
}

#[test]
fn enum_and_boolean_matches_must_be_exhaustive() {
    let err = fail("pilihan W { A, B }\ncocok W.A { nalika W.A { omong(1); } }\n");
    assert!(err.contains("ora lengkap") && err.contains("B"), "{err}");
    let err = fail("muwani b = iyo;\ncocok b { nalika iyo { omong(1); } }\n");
    assert!(err.contains("ora lengkap"), "{err}");
    let out = ok("pilihan W { A, B }\ncocok W.A { nalika W.A { omong(1); } nekora { omong(2); } }\n");
    assert_eq!(out, "1\n");
}

#[test]
fn enum_errors_are_static() {
    let err = fail("pilihan Warna { Abang, Ijo }\nmuwani w: Warna = 1;\n");
    assert!(err.contains("kudu Warna"), "{err}");
    let err = fail("pilihan Warna { Abang, Ijo }\nomong(Warna.Ungu);\n");
    assert!(err.contains("ora duwe varian"), "{err}");
    let err = fail("pilihan Warna { Abang }\npilihan Liya { X }\ncocok Warna.Abang { nalika Liya.X { omong(1); } }\n");
    assert!(err.contains("ora cocok"), "{err}");
}

#[test]
fn enum_import_export_works() {
    let dir = std::env::temp_dir().join(format!(
        "ambalang-enum-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("mkdir");
    std::fs::write(
        dir.join("warna.amb"),
        "paket warna;\nekspor pilihan Warna { Abang, Ijo }\n",
    )
    .expect("tulis modul");
    let main = dir.join("main.amb");
    std::fs::write(
        &main,
        "gawe \"warna.amb\" minangka wr;\nmuwani w: Warna = Warna.Ijo;\nomong(w == Warna.Ijo);\n",
    )
    .expect("tulis main");
    let out = Command::new(bin()).arg("run").arg(&main).output().expect("run");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "iyo\n");
}

#[test]
fn diagnostics_include_source_snippet() {
    let err = fail("muwani umur = 20;\numur = \"a\";\n");
    assert!(err.contains("|"), "{err}");
    assert!(err.contains("^"), "{err}");
}

#[test]
fn wgsl_supports_math_builtins_and_range_loops() {
    let path = source_file(
        "gawe hitung(x: desimal): desimal {\n    muwani total = 0.0;\n    coli i ing 0..3 {\n        total += akar(x) + sin(x);\n    }\n    balek total;\n}\n",
    );
    let out = Command::new(bin())
        .arg("emit-wgsl")
        .arg(&path)
        .output()
        .expect("emit-wgsl");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let wgsl = String::from_utf8_lossy(&out.stdout);
    assert!(wgsl.contains("for (var v_i: i32"), "{wgsl}");
    assert!(wgsl.contains("sqrt("), "{wgsl}");
    assert!(wgsl.contains("sin("), "{wgsl}");
}

#[test]
fn string_interpolation_joins_expressions_as_text() {
    let out = ok("muwani jeneng = \"Amba\";\nmuwani n = 2;\nomong(\"Halo, ${jeneng}! ${n + 1} kali\");\n");
    assert_eq!(out, "Halo, Amba! 3 kali\n");
}

#[test]
fn interpolation_handles_nesting_braces_and_escapes() {
    let out = ok(
        "muwani o = {jeneng: \"Joko\"};\nomong(\"${{a: 1}.a} ${o.jeneng} {}\");\nomong(\"\\${ora interpolasi}\");\n",
    );
    assert_eq!(out, "1 Joko {}\n${ora interpolasi}\n");
}

#[test]
fn interpolation_rejects_empty_expressions() {
    let err = fail("omong(\"${}\");\n");
    assert!(err.contains("interpolasi kosong"), "{err}");
}

#[test]
fn short_declaration_is_mutable_and_inferred() {
    let out = ok("x := 1;\nx += 2;\nomong(x);\nomong(\"${x}\");\n");
    assert_eq!(out, "3\n3\n");
}

#[test]
fn extended_stdlib_modules_work() {
    let path = format!(
        "{}/examples/18_pustaka_luwih.amb",
        env!("CARGO_MANIFEST_DIR")
    );
    let out = Command::new(bin()).arg("run").arg(&path).output().expect("run");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    for expected in [
        "jarak: 5.0",
        "rata: 2.5",
        "heap: 1,3,5",
        "lru b: kosong",
        "hex: 000fff10",
        "unhex: [0, 255, 16]",
        "email: iyo",
        "Halo Amba, skor 9!",
    ] {
        assert!(stdout.contains(expected), "ora ana '{expected}' ing:\n{stdout}");
    }
}

fn libpython_tersedia() -> bool {
    let out = Command::new("python3")
        .args([
            "-c",
            "import sysconfig, os; lib=sysconfig.get_config_var('LDLIBRARY'); d=sysconfig.get_config_var('LIBDIR'); print(bool(lib and os.path.exists(os.path.join(d or '', lib))))",
        ])
        .output();
    matches!(out, Ok(out) if out.status.success() && String::from_utf8_lossy(&out.stdout).trim() == "True")
}

#[test]
fn python_bridge_imports_and_calls_real_modules() {
    if !libpython_tersedia() {
        eprintln!("dilewati: libpython ora kasedhiya");
        return;
    }
    let out = ok(
        "muwani json = py_impor(\"json\");\nmuwani data = py_panggil(json, \"loads\", [\"{\\\"a\\\": 1}\"]);\nomong(py_nilai(py_ambil(data, \"a\")));\nomong(py_nilai(py_panggil(json, \"dumps\", [{x: 1}])));\n",
    );
    assert_eq!(out, "1\n{\"x\": 1}\n");
}

#[test]
fn python_native_syntax_uses_ambalang_style() {
    if !libpython_tersedia() {
        eprintln!("dilewati: libpython ora kasedhiya");
        return;
    }
    let out = ok(
        "rodok json minangka j;\nmuwani d = j.loads(\"{\\\"a\\\": 1}\");\nomong(d[\"a\"]);\nd[\"b\"] = 2;\nomong(j.dumps(d));\n",
    );
    assert_eq!(out, "1\n{\"a\": 1, \"b\": 2}\n");
}

#[test]
fn graph_bitset_fraction_and_automation_work() {
    let out = ok(
        "gawe \"std/collections/graph.amb\" minangka gr;\ngawe \"std/collections/bitset.amb\" minangka bs;\ngawe \"std/math/fraction.amb\" minangka fr;\ngawe \"std/otomatisasi.amb\" minangka ot;\nmuwani g = gr.graf();\ngr.tambah_sisi(g, \"a\", \"b\");\ngr.tambah_sisi(g, \"b\", \"c\");\nomong(gabung(gr.bfs(g, \"a\"), \",\"));\nomong(gabung(gr.urutan_topologis(g), \",\"));\nmuwani s = anyar bs.BitSet();\ns.pasang(3);\ns.pasang(7);\nomong(s.cacah());\nomong(fr.teks(fr.tambah(fr.pecahan(1, 2), fr.pecahan(1, 3))));\nomong(trim(ot.output(\"echo saka-shell\")));\n",
    );
    assert_eq!(out, "a,b,c\na,b,c\n2\n5/6\nsaka-shell\n");
}

#[test]
fn sirah_header_pairs_with_amb_implementation() {
    let dir = std::env::temp_dir().join(format!(
        "ambalang-sirah-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("mkdir");
    std::fs::write(
        dir.join("mtk.sirah"),
        "paket mtk;\nekspor gawe tambah(a: angka, b: angka): angka;\n",
    )
    .expect("tulis header");
    std::fs::write(
        dir.join("mtk.amb"),
        "gawe tambah(a: angka, b: angka): angka {\n    balek a + b;\n}\n",
    )
    .expect("tulis implementasi");
    let main = dir.join("main.amb");
    std::fs::write(&main, "gawe \"mtk.sirah\" minangka m;\nomong(m.tambah(2, 3));\n")
        .expect("tulis main");
    let out = Command::new(bin()).arg("run").arg(&main).output().expect("run");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "5\n");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn sirah_requires_matching_implementation() {
    let dir = std::env::temp_dir().join(format!(
        "ambalang-sirah-err-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("mkdir");
    std::fs::write(
        dir.join("lib.sirah"),
        "ekspor gawe f(a: angka): angka;\n",
    )
    .expect("tulis header");
    let main = dir.join("main.amb");
    std::fs::write(&main, "gawe \"lib.sirah\" minangka l;\nomong(l.f(1));\n").expect("tulis main");

    let out = Command::new(bin()).arg("check").arg(&main).output().expect("check");
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("butuh implementasi"), "{err}");

    std::fs::write(
        dir.join("lib.amb"),
        "gawe f(a: teks): teks {\n    balek a;\n}\n",
    )
    .expect("tulis implementasi salah");
    let out = Command::new(bin()).arg("check").arg(&main).output().expect("check");
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("nanging teks"), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn sirah_can_be_a_header_only_library() {
    let dir = std::env::temp_dir().join(format!(
        "ambalang-sirah-only-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("mkdir");
    std::fs::write(
        dir.join("mandiri.sirah"),
        "paket mandiri;\nekspor gawe pinggih(n: angka): angka {\n    balek n * 2;\n}\n",
    )
    .expect("tulis header");
    let main = dir.join("main.amb");
    std::fs::write(&main, "gawe \"mandiri.sirah\" minangka m;\nomong(m.pinggih(21));\n")
        .expect("tulis main");
    let out = Command::new(bin()).arg("run").arg(&main).output().expect("run");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "42\n");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn algorithm_text_crypto_complex_trie_and_ip_modules_work() {
    let out = ok(
        "gawe \"std/algo/dinamis.amb\" minangka dp;\
gawe \"std/text/slug.amb\" minangka sl;\
gawe \"std/crypto/caesar.amb\" minangka cr;\
gawe \"std/math/complex.amb\" minangka cx;\
gawe \"std/collections/trie.amb\" minangka tr;\
gawe \"std/net/ip.amb\" minangka ip;\
omong(dp.lcs(\"ambalang\", \"jawa\"));\
omong(dp.jarak_edit(\"kucing\", \"kucin\"));\
omong(dp.koin([1, 5, 6, 9], 11));\
omong(sl.slug(\"Halo, Dunia!\"));\
omong(cr.bongkar_caesar(cr.caesar(\"Halo\", 3), 3));\
omong(cx.teks(cx.ping(cx.kompleks(0.0, 1.0), cx.kompleks(0.0, 1.0))));\
muwani t = anyar tr.Trie();\nt.pasang(\"amba\");\nt.pasang(\"ambalang\");\nomong(t.ukuran());\
omong(gabung(t.kabeh_kanthi(\"amba\"), \",\"));\
omong(ip.valid(\"192.168.1.1\"));\
omong(ip.saka_angka(ip.menyang_angka(\"10.0.0.1\")));\n",
    );
    assert_eq!(
        out,
        "aa\n1\n2\nhalo-dunia\nHalo\n-1.0 + 0.0i\n2\namba,ambalang\niyo\n10.0.0.1\n"
    );
}

#[test]
fn named_arguments_reorder_and_respect_defaults() {
    let out = ok(
        "gawe salam(jeneng: teks, sapaan: teks = \"Halo\"): teks {\n    balek \"${sapaan}, ${jeneng}!\"\n}\nomong(salam(jeneng: \"Amba\"))\nomong(salam(sapaan: \"Sugeng\", jeneng: \"Joko\"))\nomong(salam(\"Budi\", sapaan: \"Hai\"))\n",
    );
    assert_eq!(out, "Halo, Amba!\nSugeng, Joko!\nHai, Budi!\n");
    let err = fail("gawe f(a: angka, b: angka) { }\nf(b: 1)\n");
    assert!(err.contains("kudu diwenehi"), "{err}");
}

#[test]
fn python_keyword_arguments_and_introspection_work() {
    if !libpython_tersedia() {
        eprintln!("dilewati: libpython ora kasedhiya");
        return;
    }
    let out = ok(
        "rodok json minangka j;\nomong(j.dumps({b: 2, a: 1}, sort_keys: iyo));\nomong(py_ana(j, \"loads\"));\nomong(py_jenis(j));\n",
    );
    assert_eq!(out, "{\"a\": 1, \"b\": 2}\niyo\nmodule\n");
}

#[test]
fn number_theory_interpolation_wrap_format_roman_base32_varint_dsu_ring_compression_regex_sudoku() {
    let out = ok(
        "gawe \"std/math/number_theory.amb\" minangka nt;\
gawe \"std/math/interpolasi.amb\" minangka ip;\
gawe \"std/text/wrap.amb\" minangka wr;\
gawe \"std/text/format.amb\" minangka fm;\
gawe \"std/text/roman.amb\" minangka rm;\
gawe \"std/encoding/base32.amb\" minangka b32;\
gawe \"std/encoding/varint.amb\" minangka vi;\
gawe \"std/collections/disjoint_set.amb\" minangka dsu;\
gawe \"std/collections/ring.amb\" minangka ring;\
gawe \"std/algo/kompresi.amb\" minangka kz;\
gawe \"std/algo/regex_lite.amb\" minangka rx;\
gawe \"std/algo/sudoku.amb\" minangka sd;\
omong(gabung(nt.saringan(10), \",\"));\
omong(nt.modpow(2, 10, 1000));\
omong(ip.peta(5, 0, 10, 0, 100));\
omong(wr.bungkus(\"a b c\", 3));\
omong(fm.ribuan(1234));\
omong(rm.menyang_romawi(9));\
omong(b32.encode([72, 105]));\
omong(vi.encode(300));\
muwani d = anyar dsu.DisjointSet(4);\nd.gabung(0, 1);\nomong(d.sambung(0, 1));\
muwani r = anyar ring.Ring(2);\nr.tulis(1);\nr.tulis(2);\nr.tulis(3);\nomong(r.kabeh());\
omong(kz.rle(\"aab\"));\
omong(rx.cocok_pola(\"ambalang\", \"b[aeiou]l\"));\
omong(rx.kecocokan_lengkap(\"abc123\", \"[a-z]+[0-9]+\"));\
muwani papan = [5,3,0,0,7,0,0,0,0, 6,0,0,1,9,5,0,0,0, 0,9,8,0,0,0,0,6,0, 8,0,0,0,6,0,0,0,3, 4,0,0,8,0,3,0,0,1, 7,0,0,0,2,0,0,0,6, 0,6,0,0,0,0,2,8,0, 0,0,0,4,1,9,0,0,5, 0,0,0,0,8,0,0,7,9];\nomong(sd.valid(sd.bongkar(papan)));\n",
    );
    assert_eq!(
        out,
        "2,3,5,7\n24\n50\na b\nc\n1,234\nIX\nJBUQ\n[172, 2]\niyo\n[2, 3]\n2a1b\niyo\niyo\niyo\n"
    );
}

#[test]
fn lambda_values_are_first_class() {
    let out = ok(
        r#"muwani pinggih = gawe (x: angka): angka { balek x * 2; };
omong(pinggih(21));
muwani fns = [pinggih, gawe (x: angka): angka { balek x + 100; }];
coli f ing fns { omong(f(5)); }
omong((gawe (a: angka, b: angka): angka { balek a + b; })(2, 3));
"#,
    );
    assert_eq!(out, "42\n10\n105\n5\n");
}

#[test]
fn lambda_captures_outer_locals_by_value() {
    let out = ok(
        r#"gawe uji() {
    muwani x = 10;
    muwani f = gawe (y: angka): angka { balek x + y; };
    x = 20;
    balek f(5);
}
omong(uji());

gawe nested() {
    muwani a = 1;
    muwani f = gawe () {
        muwani b = 2;
        balek gawe () { balek a + b; };
    };
    balek f()();
}
omong(nested());
"#,
    );
    assert_eq!(out, "15
3
");
}

#[test]
fn python_callables_tuples_and_helpers_work() {
    let out = ok(
        r#"rodok math minangka m;
muwani akar = m.sqrt;
omong("akar=" + akar(81));
muwani asil = m.frexp(8.0);
omong("tuple=" + asil[0] + ":" + asil[1]);

rodok json minangka j;
muwani xs = j.loads("[1, 2, 3]");
omong("ukur=" + py_ukur(xs));
omong("repr=" + py_repr(xs));
muwani dhaptar = py_dir(j);
omong("dir=" + ((indeks(dhaptar, "loads") >= 0) as teks));
"#,
    );
    assert_eq!(out, "akar=9.0\ntuple=0.5:4\nukur=3\nrepr=[1, 2, 3]\ndir=iyo\n");
}

#[test]
fn destructuring_declaration_binds_parts() {
    let out = ok(
        r#"muwani [a, b] = [10, 20]
omong(a + ":" + b)
muwani {jeneng: j, umur: u} = {jeneng: "Amba", umur: 3}
omong(j + ":" + u)
muwani {x} = {x: 9}
omong(x)
gawe uji() {
    muwani [p, q] = [1, 2]
    balek p + q
}
omong(uji())
"#,
    );
    assert_eq!(out, "10:20\nAmba:3\n9\n3\n");
}

#[test]
fn destructuring_checks_the_source_type() {
    let err = fail("muwani [a] = 5;\n");
    assert!(err.contains("indeks butuh"), "{err}");
}

#[test]
fn celeng_unwraps_non_null_and_rejects_null() {
    let out = ok(
        "muwani x: teks = \"isi\";\nomong(celeng(x));\nomong(celeng(kosong, \"ganti\"));\n",
    );
    assert_eq!(out, "isi\nganti\n");
    let err = fail("celeng(kosong);");
    assert!(err.contains("celeng"), "{err}");
}

#[test]
fn kecirit_runs_deferred_statements_in_reverse_scope_order() {
    let out = ok(
        r#"gawe f(): angka {
    kecirit omong("siji");
    kecirit omong("loro");
    omong("awake");
    balek 7;
}
omong(f());
"#,
    );
    assert_eq!(out, "awake\nloro\nsiji\n7\n");
}

#[test]
fn cangkeman_runs_branches_and_propagates_errors() {
    let out = ok(
        r#"gawe uji() {
    muwani x = 1;
    cangkeman {
        { x = 2; omong("jero ${x}"); }
    }
    omong("njaba ${x}");
}
uji();
"#,
    );
    assert_eq!(out, "jero 2\nnjaba 1\n");

    let out = ok(
        r#"coba {
    cangkeman { ambyar("gagal"); }
} tangkep e {
    omong("ketangkep ${e}");
}
"#,
    );
    assert_eq!(out, "ketangkep gagal\n");

    let out = ok(
        "muwani asil = cangkeman { { balek 1; } { balek 2; } };\nomong(asil[0] + asil[1]);\n",
    );
    assert_eq!(out, "3\n");
}

#[test]
fn debug_stack_trace_lists_function_frames() {
    let path = source_file(
        "gawe jero(): angka {\n    ambyar(\"boom\");\n}\ngawe njaba(): angka {\n    balek jero();\n}\nnjaba();\n",
    );
    let out = Command::new(bin())
        .args(["run", "--debug"])
        .arg(&path)
        .current_dir(path.parent().expect("direktori sumber"))
        .output()
        .expect("jalankan debug");
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("Jejak tumpukan"), "{stderr}");
    assert!(stderr.contains("ing jero"), "{stderr}");
    assert!(stderr.contains("ing njaba"), "{stderr}");
}
