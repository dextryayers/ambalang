use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn run_source(bytes: &[u8]) -> std::process::Output {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("ambalang-robust-{}-{}", std::process::id(), n));
    std::fs::create_dir_all(&dir).expect("mkdir");
    let path = dir.join("input.amb");
    std::fs::write(&path, bytes).expect("tulis input");
    let out = Command::new(env!("CARGO_BIN_EXE_ambalang"))
        .arg("emit-ast")
        .arg(&path)
        .output()
        .expect("jalankan ambalang");
    let _ = std::fs::remove_dir_all(&dir);
    out
}

fn next(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *seed
}

#[test]
fn malformed_input_never_panics() {
    let alphabet: &[u8] =
        b"muwani saklek gawe nek lekora nekora muter coli cocok nalika balek omong (){}[];:+-*/%<>=!&|^~\"'\n 0123456789abc_";
    let mut seed = 0x5EED_1234_ABCD_9876u64;
    for iter in 0..40 {
        let len = 1 + (next(&mut seed) % 400) as usize;
        let mut source = Vec::with_capacity(len);
        for _ in 0..len {
            let idx = (next(&mut seed) as usize) % alphabet.len();
            source.push(alphabet[idx]);
        }
        let out = run_source(&source);
        assert!(
            matches!(out.status.code(), Some(0) | Some(1)),
            "iterasi {iter}: status ora normal {:?}",
            out.status
        );
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            !err.contains("panicked"),
            "iterasi {iter}: panic kanggo input:\n{}",
            String::from_utf8_lossy(&source)
        );
    }
}

#[test]
fn invalid_utf8_is_rejected_without_panic() {
    let out = run_source(&[0xff, 0xfe, 0x00, 0x80, b'n', b'e', b'k']);
    assert!(matches!(out.status.code(), Some(0) | Some(1)), "{:?}", out.status);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!err.contains("panicked"), "{err}");
}

fn assert_rejected_cleanly(name: &str, source: &str) {
    let out = run_source(source.as_bytes());
    assert_eq!(out.status.code(), Some(1), "{name}: {:?}", out.status);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("kedalaman sintaks"), "{name}: {err}");
    assert!(!err.contains("panicked"), "{name}: {err}");
}

/// Interpolasi bersarang kudu gonta-ganti jinis kutip supaya lexer bisa
/// mbedakake wates saben teks.
fn nested_interpolation(n: usize) -> String {
    let quote = |i: usize| if i % 2 == 0 { '"' } else { '\'' };
    let mut out = String::new();
    for i in 0..n {
        out.push(quote(i));
        out.push_str("${");
    }
    out.push('1');
    for i in (0..n).rev() {
        out.push('}');
        out.push(quote(i));
    }
    out
}

#[test]
fn deep_nesting_is_rejected_cleanly() {
    let n = 2000;
    let cases = [
        (
            "kurung",
            format!("muwani x = {}1{};\n", "(".repeat(n), ")".repeat(n)),
        ),
        (
            "blok",
            format!("{}omong(1);{}", "nek iyo {".repeat(n), "}".repeat(n)),
        ),
        (
            "larik",
            format!("muwani x = {}1{};\n", "[".repeat(n), "]".repeat(n)),
        ),
        (
            "objek",
            format!("muwani x = {}1{};\n", "{a: ".repeat(n), "}".repeat(n)),
        ),
        ("unary", format!("muwani x = {}1;\n", "!".repeat(n))),
        (
            "panggilan",
            format!("muwani x = {}1{};\n", "f(".repeat(n), ")".repeat(n)),
        ),
        (
            "rantai field",
            format!("muwani a = 1;\nmuwani x = a{};\n", ".b".repeat(n)),
        ),
        (
            "rantai operator",
            format!("muwani x = {};\n", vec!["1"; n + 1].join("+")),
        ),
        (
            "assignment",
            format!("muwani a = 1;\n{};\n", vec!["a"; n + 1].join(" = ")),
        ),
        (
            "interpolasi",
            format!("muwani x = {};\n", nested_interpolation(n)),
        ),
    ];
    for (name, source) in cases {
        assert_rejected_cleanly(name, &source);
    }
}

#[test]
fn nesting_below_the_limit_still_compiles() {
    let source = format!(
        "muwani x = {}1{};\nomong(x);\n",
        "(".repeat(400),
        ")".repeat(400)
    );
    let out = run_source(source.as_bytes());
    assert!(out.status.success(), "{:?}", out.status);
}
