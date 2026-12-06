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

#[test]
fn deep_expression_nesting_is_rejected_cleanly() {
    let source = format!("muwani x = {}1{};\n", "(".repeat(2000), ")".repeat(2000));
    let out = run_source(source.as_bytes());
    assert_eq!(out.status.code(), Some(1), "{:?}", out.status);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("kedalaman sintaks"), "{err}");
    assert!(!err.contains("panicked"), "{err}");
}

#[test]
fn deep_block_nesting_is_rejected_cleanly() {
    let source = format!(
        "{}omong(1);{}",
        "nek iyo {".repeat(2000),
        "}".repeat(2000)
    );
    let out = run_source(source.as_bytes());
    assert_eq!(out.status.code(), Some(1), "{:?}", out.status);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("kedalaman sintaks"), "{err}");
    assert!(!err.contains("panicked"), "{err}");
}
