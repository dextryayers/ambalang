use std::collections::HashSet;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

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
        assert!(
            text.contains("/usr/bin"),
            "{script} kudu nggunakake /usr/bin minangka gawan Linux"
        );
        assert!(
            text.contains("/usr/local/bin"),
            "{script} kudu nggunakake /usr/local/bin kanggo macOS"
        );
        assert!(
            text.contains("MINGW"),
            "{script} kudu ndeteksi Windows (MINGW/MSYS/Cygwin)"
        );
        assert!(text.contains("--user"), "{script} kudu ndhukung --user");
    }
}

fn grammar_words(text: &str) -> HashSet<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

fn quoted_words(block: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = block.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len() && bytes[end] != b'"' {
                end += 1;
            }
            if end < bytes.len() {
                out.push(block[start..end].to_string());
                i = end;
            }
        }
        i += 1;
    }
    out
}

#[test]
fn textmate_grammar_covers_the_language_vocabulary() {
    let grammar = std::fs::read_to_string(
        root().join("grammars/ambalang/syntaxes/ambalang.tmLanguage.json"),
    )
    .expect("baca grammar");
    let words = grammar_words(&grammar);

    let lang = std::fs::read_to_string(root().join("src/lang.rs")).expect("baca lang.rs");
    for (label, start, end) in [
        ("keyword", "pub fn is_keyword", "pub fn is_builtin_function"),
        (
            "builtin",
            "pub fn is_builtin_function",
            "pub fn is_builtin_type_name",
        ),
    ] {
        let from = lang.find(start).unwrap_or_else(|| panic!("{start} ora ana"));
        let to = lang.find(end).unwrap_or_else(|| panic!("{end} ora ana"));
        let vocab = quoted_words(&lang[from..to]);
        assert!(!vocab.is_empty(), "{label} kosong");
        for word in vocab {
            assert!(words.contains(&word), "{label} '{word}' ora ana ing grammar");
        }
    }

    for tipe in [
        "angka", "desimal", "teks", "logika", "larik", "objek", "kosong", "janji",
        "penunjuk", "pinjaman",
    ] {
        assert!(words.contains(tipe), "tipe '{tipe}' ora ana ing grammar");
    }
    assert!(
        !grammar.contains("lek-ora"),
        "grammar ora kena mulangake sintaks ambigu"
    );
}

#[test]
fn grammar_package_declares_the_scope() {
    let package = std::fs::read_to_string(root().join("grammars/ambalang/package.json"))
        .expect("baca package.json");
    assert!(package.contains("\"license\": \"MIT\""));
    assert!(package.contains("\"scopeName\": \"source.ambalang\""));
    assert!(package.contains("syntaxes/ambalang.tmLanguage.json"));
    assert!(package.contains("language-configuration.json"));
    let config = std::fs::read_to_string(
        root().join("grammars/ambalang/language-configuration.json"),
    )
    .expect("baca konfigurasi basa");
    assert!(config.contains("lineComment"));
    assert!(config.contains("autoClosingPairs"));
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

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn temp_dir(tag: &str) -> PathBuf {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "ambalang-{tag}-{}-{n}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn repl_keeps_declarations_and_prints_expression_values() {
    use std::io::Write;
    use std::process::Stdio;

    let mut child = cli()
        .arg("repl")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("repl");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(b"muwani x = 2\nx * 3\nomong(\"hai\")\n:quit\n")
        .expect("tulis input");
    let out = child.wait_with_output().expect("tunggu repl");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout), "6\nhai\n");
}

#[test]
fn new_scaffolds_a_runnable_project() {
    let dir = temp_dir("new");
    let out = cli().arg("new").arg(&dir).output().expect("new");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = cli()
        .arg("run")
        .arg(dir.join("main.amb"))
        .output()
        .expect("run proyek");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&run.stdout), "Halo, amba!\n");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn emit_ast_dumps_the_main_module() {
    let out = cli()
        .arg("emit-ast")
        .arg(root().join("examples/01_halo.amb"))
        .output()
        .expect("emit-ast");
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("ModuleAst"), "{text}");
    assert!(text.contains("Halo, ambalang!"), "{text}");
}

#[test]
fn doctor_reports_the_toolchain() {
    let out = cli().arg("doctor").output().expect("doctor");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("compiler C"), "{text}");
    assert!(text.contains("std"), "{text}");
}

#[test]
fn debug_build_produces_a_working_binary() {
    let dir = temp_dir("debug");
    std::fs::create_dir_all(&dir).expect("mkdir");
    let exe = dir.join("halo");
    let out = cli()
        .args(["build", "--debug"])
        .arg(root().join("examples/01_halo.amb"))
        .arg("-o")
        .arg(&exe)
        .output()
        .expect("build debug");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&exe).output().expect("jalankan binary debug");
    assert!(run.status.success());
    assert_eq!(String::from_utf8_lossy(&run.stdout), "Halo, ambalang!\n");
    let _ = std::fs::remove_dir_all(&dir);
}

fn tool_exists(name: &str) -> bool {
    Command::new(name)
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

/// Kompilasi silang C hasil `emit-c` kanggo Windows (MinGW) lan macOS (Zig
/// minangka linker), yen toolchain kasebut kasedhiya ing mesin tes.
#[test]
fn generated_c_cross_compiles_for_windows_and_macos_when_available() {
    let dir = temp_dir("cross");
    std::fs::create_dir_all(&dir).expect("mkdir");
    let out = cli()
        .arg("emit-c")
        .arg(root().join("examples/01_halo.amb"))
        .output()
        .expect("emit-c");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let source = dir.join("halo.c");
    std::fs::write(&source, out.stdout).expect("tulis C");

    if tool_exists("x86_64-w64-mingw32-gcc") {
        let exe = dir.join("halo.exe");
        let out = Command::new("x86_64-w64-mingw32-gcc")
            .args(["-std=gnu11", "-pthread", "-O1"])
            .arg(&source)
            .arg("-o")
            .arg(&exe)
            .arg("-lm")
            .output()
            .expect("mingw");
        assert!(
            out.status.success(),
            "kompilasi Windows gagal:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    let zig = std::env::var("AMBALANG_ZIG")
        .ok()
        .filter(|z| !z.is_empty())
        .or_else(|| tool_exists("zig").then(|| "zig".to_string()));
    if let Some(zig) = zig {
        let exe = dir.join("halo-macos");
        let out = Command::new(zig)
            .args(["cc", "-target", "aarch64-macos", "-O1"])
            .arg(&source)
            .arg("-o")
            .arg(&exe)
            .output()
            .expect("zig");
        assert!(
            out.status.success(),
            "kompilasi macOS gagal:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn scraping_example_extracts_title_links_and_text() {
    let dir = temp_dir("scrape");
    std::fs::create_dir_all(&dir).expect("mkdir");
    let html = dir.join("kaca.html");
    std::fs::write(
        &html,
        "<html><head><title>Halo &amp; Dunia</title><style>x{}</style></head>\
         <body><a href=\"https://conto.test/a\">A</a><p>teks <b>ketok</b></p></body></html>",
    )
    .expect("tulis html");
    let out = cli()
        .arg("run")
        .arg(root().join("conto/05_scraping.amb"))
        .arg("--")
        .arg(&html)
        .arg("--json")
        .output()
        .expect("scraping");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("\"judul\":\"Halo & Dunia\""), "{text}");
    assert!(text.contains("https://conto.test/a"), "{text}");
    assert!(text.contains("teks ketok"), "{text}");
    assert!(!text.contains("x{}"), "isi style kudu dibuang: {text}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn build_cache_is_reused_and_keyed_by_source() {
    let dir = temp_dir("cache");
    std::fs::create_dir_all(&dir).expect("mkdir");
    let run = |file: &str| {
        let out = cli()
            .env("AMBALANG_CACHE", &dir)
            .arg("run")
            .arg(root().join(file))
            .output()
            .expect("run");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    };

    run("examples/01_halo.amb");
    let sawise_siji = std::fs::read_dir(&dir).expect("cache").count();
    assert_eq!(sawise_siji, 1, "cache kudu ngemot siji entri");

    run("examples/01_halo.amb");
    assert_eq!(
        std::fs::read_dir(&dir).expect("cache").count(),
        1,
        "entri cache kudu digunakake maneh"
    );

    run("examples/19_fitur_anyar.amb");
    assert_eq!(
        std::fs::read_dir(&dir).expect("cache").count(),
        2,
        "sumber beda kudu ngasilake kunci beda"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn temp_directory_can_be_overridden() {
    let dir = temp_dir("tmpdir");
    std::fs::create_dir_all(&dir).expect("mkdir");
    let out = cli()
        .env("AMBALANG_TMPDIR", &dir)
        .arg("run")
        .arg(root().join("examples/01_halo.amb"))
        .output()
        .expect("run");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout), "Halo, ambalang!\n");
    let sisa: Vec<String> = std::fs::read_dir(&dir)
        .expect("baca temp")
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    assert!(sisa.is_empty(), "sisa berkas: {sisa:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_runner_reports_pass_and_fail() {
    let dir = temp_dir("runner");
    std::fs::create_dir_all(&dir).expect("mkdir");
    std::fs::write(dir.join("lulus_test.amb"), "omong(\"ok\");\n").expect("tulis lulus");
    std::fs::write(dir.join("gagal_test.amb"), "mumet(\"sengaja\");\n").expect("tulis gagal");

    let out = cli().arg("test").arg(&dir).output().expect("test");
    assert!(!out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("lulus_test.amb"), "{text}");
    assert!(text.contains("gagal_test.amb"), "{text}");
    assert!(text.contains("1 lulus, 1 gagal"), "{text}");

    std::fs::remove_file(dir.join("gagal_test.amb")).expect("hapus gagal");
    let out = cli().arg("test").arg(&dir).output().expect("test");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

fn collect_toml(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("baca sintaks") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            collect_toml(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("toml") {
            out.push(path);
        }
    }
}

fn parse_toml_simple(text: &str) -> std::collections::HashMap<String, String> {
    let mut out = std::collections::HashMap::new();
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

#[test]
fn sintaks_branches_are_unique_and_valid() {
    let root = root();
    let mut files = Vec::new();
    collect_toml(&root.join("sintaks"), &mut files);
    assert!(files.len() >= 100, "cabang sintaks kurang: {}", files.len());

    let lang = std::fs::read_to_string(root.join("src/lang.rs")).expect("baca lang.rs");
    let mut seen = HashSet::new();
    let mut statuses = HashSet::new();
    for file in &files {
        let text = std::fs::read_to_string(file).expect("baca toml");
        let map = parse_toml_simple(&text);
        let nama = map
            .get("nama")
            .unwrap_or_else(|| panic!("nama ilang: {}", file.display()));
        assert!(
            seen.insert(nama.clone()),
            "nama sintaks dobel: {nama} ({})",
            file.display()
        );
        let kategori = map
            .get("kategori")
            .unwrap_or_else(|| panic!("kategori ilang: {}", file.display()));
        let folder = file
            .parent()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        assert_eq!(
            kategori, &folder,
            "kategori ora cocog karo folder: {}",
            file.display()
        );
        let status = map
            .get("status")
            .unwrap_or_else(|| panic!("status ilang: {}", file.display()));
        assert!(
            ["implemented", "proposed", "duplikat", "rejected"].contains(&status.as_str()),
            "status ora valid '{status}': {}",
            file.display()
        );
        statuses.insert(status.clone());
        assert!(map.contains_key("conto"), "conto ilang: {}", file.display());
        if status == "duplikat" {
            assert!(
                map.contains_key("kanonik"),
                "duplikat tanpa kanonik: {}",
                file.display()
            );
        }
        if status == "implemented"
            && matches!(map.get("jenis").map(|s| s.as_str()), Some("keyword") | Some("builtin"))
            && nama.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            assert!(
                lang.contains(nama.as_str()),
                "keyword/builtin '{nama}' ora ana ing lang.rs"
            );
        }
    }
    let words: HashSet<String> = seen
        .iter()
        .flat_map(|name| {
            name.split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .filter(|word| !word.is_empty())
                .map(str::to_string)
        })
        .collect();
    let keyword_block = &lang[lang
        .find("pub fn is_keyword")
        .expect("is_keyword")
        ..lang
        .find("pub fn is_builtin_function")
        .expect("is_builtin_function")];
    for word in quoted_words(keyword_block) {
        assert!(
            words.contains(&word),
            "keyword '{word}' ora ana ing katalog sintaks"
        );
    }
    for status in ["implemented", "proposed", "duplikat", "rejected"] {
        assert!(statuses.contains(status), "status '{status}' ora dipakai");
    }
}

#[test]
fn sintaks_command_lists_and_finds_entries() {
    let out = cli().arg("sintaks").output().expect("sintaks");
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("SINTAKS AMBALANG"), "{text}");
    assert!(text.contains("muwani"), "{text}");

    let out = cli().args(["sintaks", "coli"]).output().expect("sintaks coli");
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("coli"), "{text}");
    assert!(text.contains("for-each"), "{text}");
    assert!(text.contains("sintaks/kontrol/coli.toml"), "{text}");
}

#[test]
fn macos_udif_mish_checksum_header_is_populated() {
    let udif = std::fs::read_to_string(root().join("packaging/macos/udif.py")).expect("udif");
    assert!(udif.contains("mish += struct.pack(\">II\", CHECKSUM_CRC32, CHECKSUM_BITS)"));
}

#[test]
fn linux_deb_directory_permissions() {
    let build =
        std::fs::read_to_string(root().join("packaging/linux/build-deb.sh")).expect("build-deb");
    assert!(build.contains("find \"$STAGE\" -type d -exec chmod 755 {} +"));
}

#[test]
fn packaging_version_alignment() {
    let root = root();
    let version = env!("CARGO_PKG_VERSION");

    let read = |path: &str| std::fs::read_to_string(root.join(path)).expect("baca packaging");

    let pkgbuild = read("packaging/linux/PKGBUILD");
    assert!(pkgbuild.contains(&format!("pkgver={version}")));
    let apkbuild = read("packaging/linux/APKBUILD");
    assert!(apkbuild.contains(&format!("pkgver={version}")));
    let spec = read("packaging/linux/ambalang.spec");
    assert!(spec.contains(&format!("Version:        {version}")));

    let homebrew = read("packaging/macos/ambalang.rb");
    assert!(homebrew.contains(&format!("tags/v{version}.tar.gz")));
    assert!(homebrew.contains(&format!("ambalang {version}")));

    let grammar = read("grammars/ambalang/package.json");
    assert!(grammar.contains(&format!("\"version\": \"{version}\"")));

    let packaging_version = Command::new(root.join("packaging/version.sh"))
        .output()
        .expect("version packaging");
    assert!(packaging_version.status.success());
    assert_eq!(
        String::from_utf8_lossy(&packaging_version.stdout).trim(),
        version
    );
}

#[test]
fn windows_installer_path_is_appended_without_clobbering_or_data_loss() {
    let root = root();
    let read = |path: &str| std::fs::read_to_string(root.join(path)).expect("baca installer");

    let wix = read("packaging/windows/ambalang.wxs");
    let path_entry = wix
        .split("<Environment")
        .nth(1)
        .and_then(|s| s.split("/>").next())
        .expect("WiX PATH entry");
    assert!(path_entry.contains("Name=\"PATH\""));
    assert!(path_entry.contains("Action=\"create\""));
    assert!(path_entry.contains("Part=\"last\""));
    assert!(path_entry.contains("Separator=\";\""));
    assert!(path_entry.contains("System=\"yes\""));
    assert!(!path_entry.contains("Action=\"set\""));

    let nsis = read("packaging/windows/ambalang.nsi");
    assert!(nsis.contains("Call RemovePathEntry"));
    assert!(nsis.contains("Call Un.RemovePathEntry"));
    assert!(!nsis.contains("${UnStrRep}"));
    assert!(!nsis.contains("${StrStr}"));
    assert!(!nsis.contains("PATH\" \"$0;$INSTDIR\""));

    let inno = read("packaging/windows/ambalang.iss");
    assert!(!inno.contains("Type: filesandordirs; Name: \"{app}\""));
    assert!(!inno.contains("Type: filesandordirs; Name: \"{app}\";"));
    assert!(inno.contains("SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Environment"));
    assert!(inno.contains("RegWriteExpandStringValue(HKLM, SystemEnvironmentKey, PathValueName"));
    assert!(inno.contains("RemovePathEntry(PathList, EntryToAdd)"));
    assert!(inno.contains("RemovePathEntry(PathList, EntryToRemove)"));
    assert!(!inno.contains("{olddata};{app}"));
    assert!(!inno.contains("Pos(';' + Param + ';'"));
}

#[test]
fn windows_build_requires_and_verifies_exe_and_msi() {
    let build =
        std::fs::read_to_string(root().join("packaging/windows/build.ps1")).expect("build.ps1");
    for required in [
        "Inno Setup (ISCC.exe) dibutuhake",
        "WiX Toolset v3 (candle.exe/light.exe) dibutuhake",
        "Installer .exe ora dihasilake",
        "Installer .msi ora dihasilake",
    ] {
        assert!(build.contains(required), "kurang: {required}");
    }
    assert!(!build.contains("Write-Warning \"Inno Setup"));
    assert!(!build.contains("Write-Warning \"WiX Toolset"));
    assert!(build.contains("-dComponentGuid=$ComponentGuid"));

    let wix = std::fs::read_to_string(root().join("packaging/windows/ambalang.wxs"))
        .expect("baca ambalang.wxs");
    assert!(wix.contains("Guid=\"$(var.ComponentGuid)\""));
    let wixl = std::fs::read_to_string(root().join("packaging/windows/build-wixl.sh"))
        .expect("baca build-wixl.sh");
    assert!(wixl.contains("-D ComponentGuid=\"$COMPONENT_GUID\""));
    assert!(wixl.contains("D5F0B3E4-67A9-4C2D-8E8F-3B4C5D6E7F82"));
}

#[cfg(unix)]
#[test]
fn uninstall_removes_broken_symlinks() {
    let target = temp_dir("uninstall-symlink");
    std::fs::create_dir_all(&target).expect("mkdir");
    let path = target.join("ambalang");
    let missing = target.join("missing-target");
    std::os::unix::fs::symlink(&missing, &path).expect("symlink");

    let script = root().join("uninstall.sh");
    let out = Command::new("sh")
        .arg(script)
        .arg("--bin-dir")
        .arg(&target)
        .output()
        .expect("uninstall");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!path.is_symlink(), "broken symlink tetep ana");
    let _ = std::fs::remove_dir_all(target);
}

#[test]
fn paket_path_dependency_resolves_and_is_usable_from_imports() {
    let dir = temp_dir("paket");
    let app = dir.join("app");
    let lib = dir.join("lib");
    std::fs::create_dir_all(&app).expect("mkdir app");
    std::fs::create_dir_all(&lib).expect("mkdir lib");

    std::fs::write(
        lib.join("ambalang.toml"),
        "[proyek]\njeneng = \"lib\"\nversi = \"0.1.0\"\n",
    )
    .expect("manifest lib");
    std::fs::write(lib.join("kotak.amb"), "ekspor gawe ping(): angka { balek 42; }\n")
        .expect("sumber lib");
    std::fs::write(
        app.join("ambalang.toml"),
        "[proyek]\njeneng = \"app\"\nversi = \"0.1.0\"\n\n[dependensi.lib]\npath = \"../lib\"\nversi = \"^0.1.0\"\n",
    )
    .expect("manifest app");
    std::fs::write(
        app.join("main.amb"),
        "impor \"lib/kotak.amb\" minangka kotak;\nomong(kotak.ping());\n",
    )
    .expect("sumber app");

    let out = cli()
        .current_dir(&app)
        .args(["paket", "pasang"])
        .output()
        .expect("paket pasang");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let lock = std::fs::read_to_string(app.join("ambalang.lock")).expect("lock");
    assert!(lock.contains("[paket.lib]"), "{lock}");
    assert!(lock.contains("path = \"../lib\""), "{lock}");

    let out = cli()
        .current_dir(&app)
        .args(["run", "main.amb"])
        .output()
        .expect("run paket");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("42"));

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn fmt_command_formats_files_and_reports_check_mode() {
    let dir = temp_dir("fmt");
    std::fs::create_dir_all(&dir).expect("mkdir");
    let file = dir.join("conto.amb");
    std::fs::write(&file, "golongan K{\nmuwani x=1+2;\n}\n").expect("tulis sumber");

    let out = cli().args(["fmt", file.to_str().unwrap()]).output().expect("fmt");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let formatted = std::fs::read_to_string(&file).expect("baca hasil");
    assert!(formatted.contains("golongan K {\n    muwani x = 1 + 2;\n}"), "{formatted}");

    let out = cli()
        .args(["fmt", "--check", file.to_str().unwrap()])
        .output()
        .expect("fmt check");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));

    std::fs::write(&file, "muwani  x=1;\n").expect("tulis ulang");
    let out = cli()
        .args(["fmt", "--check", file.to_str().unwrap()])
        .output()
        .expect("fmt check gagal");
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("conto.amb"));
    let _ = std::fs::remove_dir_all(dir);
}
