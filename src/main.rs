mod ast;
mod borrow;
mod cli;
mod codegen;
mod error;
mod fmt;
mod lang;
mod lexer;
mod optimize;
mod paket;
mod parser;
mod program;
mod sintaks;
mod pustaka;
mod types;
mod wgsl;

use std::collections::hash_map::DefaultHasher;
use std::env;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io::{IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use cli::Ui;
use program::load_program;

/// Jembar tumpukan kanggo thread mesin.
///
/// Parser, pamriksa tipe, borrow checker, lan codegen kabeh rekursif liwat
/// wit AST. Kanthi budget tumpukan sing ditemtokake, watesan kedalaman
/// parser kesamber sadurunge tumpukan entek ing kabeh platform, tinimbang
/// gumantung marang ukuran bawaan thread utama (Windows mung 1 MiB).
const ENGINE_STACK: usize = 64 * 1024 * 1024;

fn main() {
    restore_sigpipe();
    let ui = Ui::detect();
    // Mesin dijalanke ing thread dhewe supaya ukuran tumpukan ora gumantung
    // marang platform.
    let engine = std::thread::Builder::new()
        .name("ambalang-engine".to_string())
        .stack_size(ENGINE_STACK)
        .spawn(move || run(&ui));
    let result = match engine {
        Ok(handle) => match handle.join() {
            Ok(result) => result,
            Err(_) => Err("mesin ambalang gagal (panic internal)".to_string()),
        },
        Err(err) => Err(format!("ora bisa nggawe thread mesin: {err}")),
    };
    if let Err(err) = result {
        ui.error(&err);
        process::exit(1);
    }
}

/// Rust nglirwakake SIGPIPE kanthi gawan, mula `println!` bakal panic nalika
/// konsumen pipa mandheg luwih dhisik (contone `ambalang emit-c ... | head`).
/// Bali menyang prilaku standar Unix supaya piranti CLI metu kanthi tenang.
#[cfg(unix)]
fn restore_sigpipe() {
    unsafe {
        extern "C" {
            fn signal(signum: i32, handler: usize) -> usize;
        }
        const SIGPIPE: i32 = 13;
        const SIG_DFL: usize = 0;
        signal(SIGPIPE, SIG_DFL);
    }
}

#[cfg(not(unix))]
fn restore_sigpipe() {}

fn run(ui: &Ui) -> std::result::Result<(), String> {
    let mut args = env::args().skip(1);
    let Some(command) = args.next() else {
        ui.help();
        return Ok(());
    };

    match command.as_str() {
        "run" => {
            let (input, program_args, debug) = parse_run_args(args)?;
            cmd_run(ui, Path::new(&input), &program_args, debug)
        }
        "build" => {
            let (input, output, debug) = parse_build_args(args)?;
            cmd_build(ui, Path::new(&input), output.as_deref(), debug)
        }
        "check" => {
            let input = args
                .next()
                .ok_or_else(|| "jalur berkas .amb dibutuhake kanggo 'check'".to_string())?;
            if args.next().is_some() {
                return Err("argumen liyane ora dingerteni kanggo 'check'".to_string());
            }
            cmd_check(ui, Path::new(&input))
        }
        "fmt" | "format" => cmd_fmt(args),
        "emit-c" => {
            let (input, output, debug) = parse_build_args(args)?;
            if debug {
                return Err("--debug mung kanggo 'run' lan 'build'".to_string());
            }
            cmd_emit_c(Path::new(&input), output.as_deref())
        }
        "emit-wgsl" => {
            let (input, only, output) = parse_wgsl_args(args)?;
            cmd_emit_wgsl(Path::new(&input), only.as_deref(), output.as_deref())
        }
        "emit-ast" => {
            let input = args
                .next()
                .ok_or_else(|| "jalur berkas .amb dibutuhake kanggo 'emit-ast'".to_string())?;
            if args.next().is_some() {
                return Err("argumen liyane ora dingerteni kanggo 'emit-ast'".to_string());
            }
            cmd_emit_ast(Path::new(&input))
        }
        "repl" => cmd_repl(ui),
        "new" => {
            let name = args
                .next()
                .ok_or_else(|| "jeneng proyek dibutuhake kanggo 'new'".to_string())?;
            if args.next().is_some() {
                return Err("argumen liyane ora dingerteni kanggo 'new'".to_string());
            }
            cmd_new(Path::new(&name))
        }
        "paket" | "package" => paket::cli(args),
        "sintaks" | "kamus" => {
            let target = args.next();
            if args.next().is_some() {
                return Err("argumen liyane ora dingerteni kanggo 'sintaks'".to_string());
            }
            cmd_sintaks(target.as_deref())
        }
        "doctor" => cmd_doctor(),
        "test" => {
            let targets: Vec<String> = args.collect();
            cmd_test(ui, &targets)
        }
        "version" | "--version" | "-V" => {
            ui.version();
            Ok(())
        }
        "help" | "--help" | "-h" => {
            ui.help();
            Ok(())
        }
        other => Err(format!(
            "printah '{other}' ora dingerteni\n  tip: coba 'ambalang help' kanggo ndeleng printah sing ana"
        )),
    }
}

fn parse_run_args(
    args: impl Iterator<Item = String>,
) -> std::result::Result<(String, Vec<String>, bool), String> {
    let mut input = None;
    let mut program_args = Vec::new();
    let mut debug = false;
    let mut passthrough = false;
    for arg in args {
        if passthrough {
            program_args.push(arg);
            continue;
        }
        match arg.as_str() {
            "--" => passthrough = true,
            "--debug" | "-g" if input.is_none() => debug = true,
            _ if input.is_none() => input = Some(arg),
            _ => program_args.push(arg),
        }
    }
    let input =
        input.ok_or_else(|| "jalur berkas .amb dibutuhake kanggo 'run'".to_string())?;
    Ok((input, program_args, debug))
}

fn parse_build_args(
    mut args: impl Iterator<Item = String>,
) -> std::result::Result<(String, Option<PathBuf>, bool), String> {
    let mut input = None;
    let mut output = None;
    let mut debug = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--debug" | "-g" => debug = true,
            "-o" | "--output" => {
                let path = args
                    .next()
                    .ok_or_else(|| "jalur output dibutuhake sawise -o".to_string())?;
                output = Some(PathBuf::from(path));
            }
            _ if input.is_none() => input = Some(arg),
            _ => return Err(format!("argumen '{arg}' ora dingerteni")),
        }
    }
    let input = input.ok_or_else(|| "jalur berkas .amb dibutuhake".to_string())?;
    Ok((input, output, debug))
}

fn cmd_run(
    ui: &Ui,
    input: &Path,
    program_args: &[String],
    debug: bool,
) -> std::result::Result<(), String> {
    let output = temp_path("exe");
    compile_with_ui(ui, input, &output, debug)?;
    if !output.exists() {
        return Err(format!(
            "binary asil ora ditemokake sawise kompilasi: {}",
            output.display()
        ));
    }
    let status = Command::new(&output)
        .args(program_args)
        .status()
        .map_err(|e| {
            format!(
                "ora bisa nglakokake '{}': {e}\n  tip: priksa DLL runtime, antivirus, lan izin berkas",
                output.display()
            )
        })?;
    let _ = fs::remove_file(&output);
    if status.success() {
        Ok(())
    } else {
        process::exit(status.code().unwrap_or(1));
    }
}

fn cmd_build(
    ui: &Ui,
    input: &Path,
    output: Option<&Path>,
    debug: bool,
) -> std::result::Result<(), String> {
    let output = output
        .map(Path::to_path_buf)
        .unwrap_or_else(|| default_output(input));
    compile_with_ui(ui, input, &output, debug)?;
    println!("{}", output.display());
    Ok(())
}

fn cmd_check(ui: &Ui, input: &Path) -> std::result::Result<(), String> {
    let started = Instant::now();
    ui.step("mriksa", &input.display().to_string());
    match check(input) {
        Ok(()) => {
            ui.done(started, None);
            println!("OK: {}", input.display());
            Ok(())
        }
        Err(err) => {
            ui.failed(started);
            Err(err)
        }
    }
}

fn check(input: &Path) -> std::result::Result<(), String> {
    let source = compile_source(input)?;
    let status = cc_command(&[], false)
        .args(["-x", "c", "-", "-fsyntax-only"])
        .stdin(Stdio::piped())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
        .and_then(|mut child| {
            child
                .stdin
                .take()
                .expect("stdin pipa")
                .write_all(source.as_bytes())?;
            child.wait()
        })
        .map_err(|e| {
            format!(
                "ora bisa nglakokake compiler C '{}': {e}\n  tip: pasang MinGW-w64 (gcc) utawa setel CC",
                c_compiler()
            )
        })?;
    if status.success() {
        Ok(())
    } else {
        Err("pemeriksaan C gagal".to_string())
    }
}

fn collect_amb_paths(path: &Path, out: &mut Vec<PathBuf>) -> std::result::Result<(), String> {
    let meta = fs::metadata(path).map_err(|e| format!("ora bisa mbukak '{}': {e}", path.display()))?;
    if meta.is_file() {
        out.push(path.to_path_buf());
        return Ok(());
    }
    if !meta.is_dir() {
        return Ok(());
    }
    let mut entries: Vec<PathBuf> = fs::read_dir(path)
        .map_err(|e| format!("ora bisa maca '{}': {e}", path.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();
    entries.sort();
    for entry in entries {
        let entry_meta = match fs::metadata(&entry) {
            Ok(meta) => meta,
            Err(_) => continue,
        };
        if entry_meta.is_dir() {
            collect_amb_paths(&entry, out)?;
        } else if entry_meta.is_file()
            && matches!(entry.extension().and_then(|e| e.to_str()), Some("amb" | "sirah"))
        {
            out.push(entry);
        }
    }
    Ok(())
}

fn cmd_fmt(args: impl Iterator<Item = String>) -> std::result::Result<(), String> {
    let mut check = false;
    let mut to_stdout = false;
    let mut inputs: Vec<String> = Vec::new();

    for arg in args {
        match arg.as_str() {
            "--check" => check = true,
            "--stdout" => to_stdout = true,
            "-h" | "--help" => {
                println!("PANGUUNAAN: ambalang fmt [--check] [--stdout] <berkas|direktori|->...");
                return Ok(());
            }
            "-" => inputs.push(arg),
            other if other.starts_with('-') => {
                return Err(format!("opsi ora dingerteni kanggo 'fmt': {other}"))
            }
            _ => inputs.push(arg),
        }
    }

    if inputs.is_empty() {
        return Err("jalur berkas utawa direktori dibutuhake kanggo 'fmt'".to_string());
    }
    if check && to_stdout {
        return Err("'--check' lan '--stdout' ora bisa bebarengan".to_string());
    }

    let mut files: Vec<String> = Vec::new();
    for input in inputs {
        if input == "-" {
            files.push(input);
        } else {
            let mut found = Vec::new();
            collect_amb_paths(Path::new(&input), &mut found)?;
            files.extend(found.into_iter().map(|path| path.to_string_lossy().into_owned()));
        }
    }
    if files.is_empty() {
        return Err("ora ana berkas .amb utawa .sirah sing ditemokake".to_string());
    }
    if to_stdout && files.len() > 1 {
        return Err("'--stdout' mung kanggo siji berkas".to_string());
    }

    let mut needs_format = false;
    for file in files {
        let (source, label) = if file == "-" {
            let mut source = String::new();
            std::io::stdin()
                .read_to_string(&mut source)
                .map_err(|e| format!("ora bisa maca stdin: {e}"))?;
            (source, "<stdin>".to_string())
        } else {
            (
                fs::read_to_string(&file).map_err(|e| format!("ora bisa maca '{file}': {e}"))?,
                file.clone(),
            )
        };
        let formatted = fmt::format_source(&source);

        if check {
            if formatted != source {
                needs_format = true;
                println!("{label}");
            }
            continue;
        }
        if to_stdout || file == "-" {
            print!("{formatted}");
        } else if formatted != source {
            fs::write(&file, formatted).map_err(|e| format!("ora bisa nulis '{file}': {e}"))?;
        }
    }

    if needs_format {
        return Err("sawetara berkas durung diformat".to_string());
    }
    Ok(())
}

fn cmd_emit_c(input: &Path, output: Option<&Path>) -> std::result::Result<(), String> {
    let source = compile_source(input)?;
    if let Some(path) = output {
        fs::write(path, source)
            .map_err(|e| format!("ora bisa nulis '{}': {e}", path.display()))?;
        println!("{}", path.display());
    } else {
        print!("{source}");
    }
    Ok(())
}

fn parse_wgsl_args(
    mut args: impl Iterator<Item = String>,
) -> std::result::Result<(String, Option<String>, Option<PathBuf>), String> {
    let input = args
        .next()
        .ok_or_else(|| "jalur berkas .amb dibutuhake".to_string())?;
    let mut only = None;
    let mut output = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--fungsi" => {
                let name = args
                    .next()
                    .ok_or_else(|| "jeneng fungsi dibutuhake sawise --fungsi".to_string())?;
                only = Some(name);
            }
            "-o" | "--output" => {
                let path = args
                    .next()
                    .ok_or_else(|| "jalur output dibutuhake sawise -o".to_string())?;
                output = Some(PathBuf::from(path));
            }
            other => return Err(format!("argumen '{other}' ora dingerteni")),
        }
    }
    Ok((input, only, output))
}

fn cmd_emit_wgsl(
    input: &Path,
    only: Option<&str>,
    output: Option<&Path>,
) -> std::result::Result<(), String> {
    let mut program = load_program(input).map_err(|d: error::Diag| d.render())?;
    optimize::optimize_program(&mut program);
    let source = wgsl::generate(&program, only).map_err(|d: error::Diag| d.render())?;
    if let Some(path) = output {
        fs::write(path, source)
            .map_err(|e| format!("ora bisa nulis '{}': {e}", path.display()))?;
        println!("{}", path.display());
    } else {
        print!("{source}");
    }
    Ok(())
}

fn compile_with_ui(
    ui: &Ui,
    input: &Path,
    output: &Path,
    debug: bool,
) -> std::result::Result<(), String> {
    let started = Instant::now();
    let source = match ui.animate(&format!("nyusun {}", input.display()), || compile_source(input)) {
        Ok(source) => source,
        Err(err) => {
            ui.failed(started);
            return Err(err);
        }
    };
    match compile_from_source(&source, input, output, debug) {
        Ok(()) => {
            ui.done(started, None);
            Ok(())
        }
        Err(err) => {
            ui.failed(started);
            Err(err)
        }
    }
}

/// Direktori cache kompilasi: AMBALANG_CACHE, utawa cache standar OS.
/// AMBALANG_NO_CACHE mateni cache.
fn cache_root() -> Option<PathBuf> {
    if env::var_os("AMBALANG_NO_CACHE").is_some() {
        return None;
    }
    if let Some(dir) = env::var_os("AMBALANG_CACHE") {
        if !dir.is_empty() {
            return Some(PathBuf::from(dir));
        }
    }
    if cfg!(windows) {
        return env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .map(|p| p.join("ambalang").join("cache"));
    }
    if cfg!(target_os = "macos") {
        return env::var_os("HOME")
            .map(PathBuf::from)
            .map(|p| p.join("Library").join("Caches").join("ambalang"));
    }
    env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .map(|p| p.join("ambalang"))
}

fn cache_extension() -> &'static str {
    if cfg!(windows) {
        "exe"
    } else {
        "bin"
    }
}

fn cache_key(source: &str, debug: bool) -> u64 {
    let mut h = DefaultHasher::new();
    cli::VERSION.hash(&mut h);
    env::consts::OS.hash(&mut h);
    env::consts::ARCH.hash(&mut h);
    c_compiler().hash(&mut h);
    debug.hash(&mut h);
    source.hash(&mut h);
    h.finish()
}

fn copy_executable(from: &Path, to: &Path) -> std::result::Result<(), String> {
    fs::copy(from, to).map_err(|e| {
        format!(
            "ora bisa nyalin '{}' menyang '{}': {e}",
            from.display(),
            to.display()
        )
    })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(to, fs::Permissions::from_mode(0o755));
    }
    Ok(())
}

fn simpen_cache(cache: &Path, cached: &Path, output: &Path) {
    if fs::create_dir_all(cache).is_err() {
        return;
    }
    let mut tmp = cached.to_path_buf();
    tmp.set_extension(format!("tmp{}", process::id()));
    if fs::copy(output, &tmp).is_ok() && fs::rename(&tmp, cached).is_err() {
        let _ = fs::remove_file(&tmp);
    }
}

fn compile(input: &Path, output: &Path, debug: bool) -> std::result::Result<(), String> {
    let source = compile_source(input)?;
    compile_from_source(&source, input, output, debug)
}

fn compile_from_source(
    source: &str,
    input: &Path,
    output: &Path,
    debug: bool,
) -> std::result::Result<(), String> {
    if let Some(cache) = cache_root() {
        let key = cache_key(source, debug);
        let cached = cache.join(format!("{key:016x}.{}", cache_extension()));
        if cached.is_file() {
            return copy_executable(&cached, output);
        }
        compile_c(source, output, debug)
            .map_err(|e| format!("{e}\n  sumber  : {}", input.display()))?;
        simpen_cache(&cache, &cached, output);
        return Ok(());
    }

    compile_c(source, output, debug)
        .map_err(|e| format!("{e}\n  sumber  : {}", input.display()))
}

fn compile_c(source: &str, output: &Path, debug: bool) -> std::result::Result<(), String> {
    let mut child = cc_command(&[], debug)
        .args(["-x", "c", "-", "-o"])
        .arg(output)
        .arg("-lm")
        .stdin(Stdio::piped())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| {
            format!(
                "ora bisa nglakokake compiler C '{}': {e}\n  tip: pasang MinGW-w64 (gcc) utawa setel CC",
                c_compiler()
            )
        })?;
    child
        .stdin
        .take()
        .expect("stdin pipa")
        .write_all(source.as_bytes())
        .map_err(|e| format!("ora bisa ngirim sumber C menyang compiler: {e}"))?;
    let status = child
        .wait()
        .map_err(|e| format!("compiler C gagal: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "kompilasi C gagal\n  compiler: {}\n  output  : {}",
            c_compiler(),
            output.display()
        ))
    }
}

fn compile_source(input: &Path) -> std::result::Result<String, String> {
    let mut program = load_program(input).map_err(|d: error::Diag| d.render())?;
    optimize::optimize_program(&mut program);
    codegen::generate(&program).map_err(|d: error::Diag| d.render())
}

fn c_compiler() -> String {
    // Windows ora duwe `cc`; MinGW-w64 nyedhiyakake `gcc` lan winpthreads.
    let default_cc = if cfg!(windows) { "gcc" } else { "cc" };
    env::var("CC").unwrap_or_else(|_| default_cc.to_string())
}

fn cc_command(extra: &[&str], debug: bool) -> Command {
    let mut cmd = Command::new(c_compiler());
    cmd.arg("-std=gnu11");
    if !cfg!(target_os = "macos") {
        cmd.arg("-pthread");
    }
    if cfg!(target_os = "linux") {
        cmd.arg("-ldl");
    }
    if debug {
        cmd.args(["-O0", "-g", "-fno-omit-frame-pointer", "-DAMBALANG_DEBUG"]);
    } else {
        cmd.arg("-O2");
    }
    cmd.args(extra);
    cmd
}

fn default_output(input: &Path) -> PathBuf {
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("a.out");
    let mut out = input.with_file_name(stem);
    if cfg!(windows) {
        out.set_extension("exe");
    }
    out
}

const REPL_HELP: &str = "\
Pandhuan REPL:
  <ekspresi>        Evaluasi lan tampilake asile
  muwani x = 1      Deklarasi disimpen ing sesi
  x := 1            Deklarasi singkat disimpen ing sesi
  :help             Pandhuan iki
  :reset            Ngosongake sesi
  :metu, :quit      Metu saka REPL
";

fn cmd_repl(ui: &Ui) -> std::result::Result<(), String> {
    let interactive = std::io::stdin().is_terminal();
    let mut session: Vec<String> = Vec::new();
    if interactive {
        println!(
            "ambalang repl {} · :help kanggo pandhuan, :metu kanggo metu",
            cli::VERSION
        );
    }
    let stdin = std::io::stdin();
    let mut pending = String::new();
    loop {
        if interactive {
            if pending.is_empty() {
                print!("amb> ");
            } else {
                print!("..> ");
            }
            let _ = std::io::stdout().flush();
        }
        let mut line = String::new();
        let read = stdin
            .read_line(&mut line)
            .map_err(|e| format!("ora bisa maca input: {e}"))?;
        if read == 0 {
            break;
        }
        if pending.is_empty() {
            let trimmed = line.trim();
            if let Some(command) = trimmed.strip_prefix(':') {
                match command.split_whitespace().next().unwrap_or("") {
                    "quit" | "q" | "metu" => break,
                    "reset" => {
                        session.clear();
                        println!("sesi direset");
                    }
                    "help" | "h" | "?" => print!("{REPL_HELP}"),
                    other => {
                        println!("printah REPL '{other}' ora dingerteni; coba :help");
                    }
                }
                continue;
            }
        }
        pending.push_str(&line);
        if brace_balance(&pending) > 0 {
            continue;
        }
        let snippet = pending.trim().to_string();
        pending.clear();
        if snippet.is_empty() {
            continue;
        }
        let result = if repl_persists(&snippet) {
            match eval_repl(&session, &snippet, false) {
                Ok(()) => {
                    session.push(snippet);
                    Ok(())
                }
                Err(err) => Err(err),
            }
        } else {
            match eval_repl(&session, &snippet, true) {
                Ok(()) => Ok(()),
                Err(expr_err) => match eval_repl(&session, &snippet, false) {
                    Ok(()) => Ok(()),
                    Err(_) => Err(expr_err),
                },
            }
        };
        if let Err(err) = result {
            ui.error(&err);
        }
    }
    Ok(())
}

/// Cek imbangan kurung kurawal ing njaba teks lan komentar, kanggo nglanjutake
/// input multi-baris ing REPL.
fn brace_balance(source: &str) -> i32 {
    let chars: Vec<char> = source.chars().collect();
    let mut depth = 0;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut line_comment = false;
    let mut block_comment = false;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if line_comment {
            if c == '\n' {
                line_comment = false;
            }
        } else if block_comment {
            if c == '*' && chars.get(i + 1) == Some(&'/') {
                block_comment = false;
                i += 1;
            }
        } else if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
        } else {
            match c {
                '"' | '\'' => quote = Some(c),
                '#' => line_comment = true,
                '/' if chars.get(i + 1) == Some(&'/') => {
                    line_comment = true;
                    i += 1;
                }
                '/' if chars.get(i + 1) == Some(&'*') => {
                    block_comment = true;
                    i += 1;
                }
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
        }
        i += 1;
    }
    depth
}

fn repl_persists(line: &str) -> bool {
    let first = line.split_whitespace().next().unwrap_or("");
    matches!(
        first,
        "muwani"
            | "saklek"
            | "gawe"
            | "golongan"
            | "pilihan"
            | "tipe"
            | "impor"
            | "paket"
            | "ekspor"
            | "barengan"
    ) || line.contains(":=")
        || looks_like_assignment(line)
}

fn looks_like_assignment(line: &str) -> bool {
    let bytes = line.as_bytes();
    let mut i = 0;
    if !bytes
        .first()
        .map_or(false, |b| b.is_ascii_alphabetic() || *b == b'_')
    {
        return false;
    }
    while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
        i += 1;
    }
    while i < bytes.len() && bytes[i] == b' ' {
        i += 1;
    }
    let rest = &line[i..];
    ["+=", "-=", "*=", "/=", "%=", "="]
        .iter()
        .any(|op| rest.starts_with(op))
        && !rest.starts_with("==")
}

fn eval_repl(
    session: &[String],
    snippet: &str,
    as_expression: bool,
) -> std::result::Result<(), String> {
    let mut source = String::new();
    for line in session {
        source.push_str(line);
        source.push('\n');
    }
    if as_expression {
        source.push_str("muwani __repl_asil = (\n");
        source.push_str(snippet);
        source.push_str("\n);\nnek opo __repl_asil != \"kosong\" {\n    omong(__repl_asil);\n}\n");
    } else {
        source.push_str(snippet);
        source.push('\n');
    }

    let path = temp_path("amb");
    fs::write(&path, source).map_err(|e| format!("ora bisa nulis sesi REPL: {e}"))?;
    let label = path.display().to_string();
    let exe = temp_path("exe");
    if let Err(err) = compile(&path, &exe, false) {
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(&exe);
        return Err(err.replace(&label, "<repl>"));
    }
    let _ = fs::remove_file(&path);

    let status = Command::new(&exe).status();
    let _ = fs::remove_file(&exe);
    match status {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!(
            "program rampung kanthi status {}",
            status.code().unwrap_or(1)
        )),
        Err(e) => Err(format!("ora bisa nglakokake program REPL: {e}")),
    }
}

const NEW_PROJECT: &str = r#"gawe salam(jeneng: teks): teks {
    balek "Halo, ${jeneng}!";
}

muwani jeneng = "amba";
omong(salam(jeneng));
"#;

fn cmd_new(dir: &Path) -> std::result::Result<(), String> {
    if dir.exists() {
        return Err(format!("'{}' wis ana", dir.display()));
    }
    fs::create_dir_all(dir)
        .map_err(|e| format!("ora bisa nggawe direktori '{}': {e}", dir.display()))?;
    let main = dir.join("main.amb");
    fs::write(&main, NEW_PROJECT)
        .map_err(|e| format!("ora bisa nulis '{}': {e}", main.display()))?;
    println!("{}", main.display());
    Ok(())
}

/// Golek shared library CPython nganggo interpreter sing kasedhiya.
/// Windows nganggo `python`/`py` lan `.dll`; macOS butuh `.dylib`.
fn python_status() -> String {
    if let Ok(lib) = env::var("AMBALANG_PYTHON_LIB") {
        if !lib.is_empty() {
            return format!("{lib} (saka AMBALANG_PYTHON_LIB, jembatan py_*)");
        }
    }
    let commands: &[&str] = if cfg!(windows) {
        &["python", "python3", "py"]
    } else {
        &["python3", "python"]
    };
    let script = r#"import os, sys, sysconfig
lib = sysconfig.get_config_var('LDLIBRARY') or ''
names = [lib]
if sys.platform == 'darwin':
    names.append('libpython%d.%d.dylib' % sys.version_info[:2])
elif os.name == 'nt':
    names.append('python%d%d.dll' % sys.version_info[:2])
dirs = [sysconfig.get_config_var('LIBDIR') or '', sysconfig.get_config_var('LIBPL') or '', os.path.dirname(sys.executable), os.path.join(sys.base_prefix, 'lib'), os.path.join(sys.base_prefix, 'Lib')]
for name in names:
    for d in dirs:
        p = os.path.join(d, name)
        if name and os.path.exists(p):
            print(p)
            raise SystemExit
print('')
"#;
    for command in commands {
        let Ok(out) = Command::new(command).args(["-c", script]).output() else {
            continue;
        };
        if !out.status.success() {
            continue;
        }
        let lib = String::from_utf8_lossy(&out.stdout).trim().to_string();
        return if lib.is_empty() {
            format!("{command} (ora ana libpython; jembatan py_* mati)")
        } else {
            format!("{lib} (jembatan py_*)")
        };
    }
    "ora ditemokake (jembatan py_* mati)".to_string()
}

fn cmd_sintaks(target: Option<&str>) -> std::result::Result<(), String> {
    if let Some(name) = target {
        let entri = sintaks::golek(name)
            .ok_or_else(|| format!("sintaks '{name}' ora ana ing katalog"))?;
        println!("{}  ({})", entri.nama, entri.kategori);
        println!("  berkas : sintaks/{}", entri.path);
        println!("  status : {}", entri.status);
        println!("  jenis  : {}", entri.jenis);
        println!("  fungsi : {}", entri.fungsi);
        println!("  conto  : {}", entri.conto);
        if let Some(kanonik) = entri.kanonik {
            println!("  kanonik: {kanonik}");
        }
        return Ok(());
    }

    let kabeh = sintaks::kabeh();
    println!("SINTAKS AMBALANG ({} cabang)", kabeh.len());
    let mut last = String::new();
    for entri in kabeh {
        if entri.kategori != last {
            println!("\n{}/", entri.kategori);
            last = entri.kategori.clone();
        }
        println!(
            "  {:<24} [{}] {}",
            entri.nama, entri.status, entri.fungsi
        );
    }
    Ok(())
}

fn cmd_doctor() -> std::result::Result<(), String> {
    println!("ambalang {}", cli::VERSION);
    println!("  platform   : {} {}", env::consts::OS, env::consts::ARCH);
    let cc = c_compiler();
    let cc_ok = match Command::new(&cc).arg("--version").output() {
        Ok(out) if out.status.success() => {
            let first = String::from_utf8_lossy(&out.stdout)
                .lines()
                .next()
                .unwrap_or("")
                .to_string();
            println!("  compiler C : {} ({})", cc, first);
            true
        }
        _ => {
            println!("  compiler C : {} (ora ditemokake)", cc);
            false
        }
    };
    println!("  python     : {}", python_status());
    let tmp = temp_root();
    let _ = fs::create_dir_all(&tmp);
    let probe = tmp.join(format!("ambalang-doctor-{}", process::id()));
    let tmp_ok = fs::write(&probe, b"x").is_ok();
    let _ = fs::remove_file(&probe);
    if tmp_ok {
        println!("  temp       : {} (bisa ditulisi)", tmp.display());
    } else {
        println!(
            "  temp       : {} (ORA bisa ditulisi; setel AMBALANG_TMPDIR)",
            tmp.display()
        );
    }
    match cache_root() {
        Some(dir) => println!("  cache      : {}", dir.display()),
        None => println!("  cache      : mati (AMBALANG_NO_CACHE)"),
    }
    println!("  std        : {} modul ditanam", pustaka::MODULES.len());
    if let Ok(path) = env::current_exe() {
        println!("  executable : {}", path.display());
    }
    if !tmp_ok {
        return Err(format!(
            "direktori sauntara '{}' ora bisa ditulisi; setel AMBALANG_TMPDIR",
            tmp.display()
        ));
    }
    if cc_ok {
        Ok(())
    } else {
        Err(format!(
            "compiler C '{}' ora ditemokake; 'run' lan 'build' ora bakal bisa",
            cc
        ))
    }
}

fn cmd_test(ui: &Ui, targets: &[String]) -> std::result::Result<(), String> {
    let files = collect_tests(targets)?;
    if files.is_empty() {
        return Err("ora ana berkas tes (*_test.amb)".to_string());
    }
    let mut passed = 0usize;
    let mut failed = 0usize;
    for file in &files {
        let started = Instant::now();
        let exe = temp_path("exe");
        let result = compile(file, &exe, false).and_then(|()| {
            let status = Command::new(&exe)
                .status()
                .map_err(|e| format!("ora bisa nglakokake tes: {e}"))?;
            if status.success() {
                Ok(())
            } else {
                Err(format!("status {}", status.code().unwrap_or(1)))
            }
        });
        let _ = fs::remove_file(&exe);
        let label = file.display().to_string();
        let millis = started.elapsed().as_millis();
        match result {
            Ok(()) => {
                passed += 1;
                ui.outcome(true, &label, &format!("{millis} ms"));
            }
            Err(err) => {
                failed += 1;
                ui.outcome(false, &label, &format!("{millis} ms · {err}"));
            }
        }
    }
    ui.summary(passed, failed);
    if failed > 0 {
        process::exit(1);
    }
    Ok(())
}

fn collect_tests(targets: &[String]) -> std::result::Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    let roots: Vec<PathBuf> = if targets.is_empty() {
        vec![PathBuf::from(".")]
    } else {
        targets.iter().map(PathBuf::from).collect()
    };
    for root in roots {
        if root.is_dir() {
            collect_tests_in(&root, &mut files)?;
        } else if root.is_file() {
            files.push(root);
        } else {
            return Err(format!("'{}' ora ditemokake", root.display()));
        }
    }
    files.sort();
    files.dedup();
    Ok(files)
}

fn collect_tests_in(dir: &Path, out: &mut Vec<PathBuf>) -> std::result::Result<(), String> {
    let entries =
        fs::read_dir(dir).map_err(|e| format!("ora bisa maca '{}': {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("ora bisa maca '{}': {e}", dir.display()))?;
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if path.is_dir() {
            if name.starts_with('.') || name == "target" {
                continue;
            }
            collect_tests_in(&path, out)?;
        } else if name.ends_with("_test.amb") {
            out.push(path);
        }
    }
    Ok(())
}

fn cmd_emit_ast(input: &Path) -> std::result::Result<(), String> {
    let program = load_program(input).map_err(|d| d.render())?;
    let module = &program.modules[program.main];
    println!("// {}", module.path.display());
    if let Some(package) = &module.ast.package {
        println!("// paket {}", package.name);
    }
    println!("{:#?}", module.ast);
    Ok(())
}

/// Direktori sauntara: AMBALANG_TMPDIR yen disetel, utawa temp sistem.
/// Windows asring ngenggonake temp ing drive C:, mula variabel iki migunani
/// nalika drive kasebut kebak utawa ora bisa ditulisi.
fn temp_root() -> PathBuf {
    env::var_os("AMBALANG_TMPDIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
}

fn temp_path(extension: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = temp_root();
    let _ = fs::create_dir_all(&dir);
    dir.join(format!("ambalang-{}-{}.{}", process::id(), nanos, extension))
}
