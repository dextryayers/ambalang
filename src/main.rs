mod ast;
mod borrow;
mod codegen;
mod error;
mod lang;
mod lexer;
mod parser;
mod program;
mod pustaka;
mod types;
mod wgsl;

use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use program::load_program;

const HELP: &str = "\
Ambalang - compiler basa Jawa

Panggunaan:
  ambalang run <berkas.amb> [--] [argumen...]
  ambalang build <berkas.amb> [-o <output>]
  ambalang check <berkas.amb>
  ambalang emit-c <berkas.amb> [-o <output>]
  ambalang emit-wgsl <berkas.amb> [--fungsi <nama>] [-o <output>]
  ambalang version
  ambalang help

Contoh:
  ambalang run examples/01_halo.amb
  ambalang build examples/01_halo.amb -o halo
  ambalang emit-c examples/01_halo.amb > program.c
";

fn main() {
    if let Err(err) = run() {
        eprintln!("ambalang: {err}");
        process::exit(1);
    }
}

fn run() -> std::result::Result<(), String> {
    let mut args = env::args().skip(1);
    let Some(command) = args.next() else {
        print!("{HELP}");
        return Ok(());
    };

    match command.as_str() {
        "run" => {
            let input = args
                .next()
                .ok_or_else(|| "jalur berkas .amb dibutuhake kanggo 'run'".to_string())?;
            let mut program_args: Vec<String> = args.collect();
            if program_args.first().map(String::as_str) == Some("--") {
                program_args.remove(0);
            }
            cmd_run(Path::new(&input), &program_args)
        }
        "build" => {
            let (input, output) = parse_build_args(args)?;
            cmd_build(Path::new(&input), output.as_deref())
        }
        "check" => {
            let input = args
                .next()
                .ok_or_else(|| "jalur berkas .amb dibutuhake kanggo 'check'".to_string())?;
            if args.next().is_some() {
                return Err("argumen liyane ora dingerteni kanggo 'check'".to_string());
            }
            cmd_check(Path::new(&input))
        }
        "emit-c" => {
            let (input, output) = parse_build_args(args)?;
            cmd_emit_c(Path::new(&input), output.as_deref())
        }
        "emit-wgsl" => {
            let (input, only, output) = parse_wgsl_args(args)?;
            cmd_emit_wgsl(Path::new(&input), only.as_deref(), output.as_deref())
        }
        "version" | "--version" | "-V" => {
            println!("ambalang {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "help" | "--help" | "-h" => {
            print!("{HELP}");
            Ok(())
        }
        other => Err(format!("printah '{other}' ora dingerteni; coba 'ambalang help'")),
    }
}

fn parse_build_args(
    mut args: impl Iterator<Item = String>,
) -> std::result::Result<(String, Option<PathBuf>), String> {
    let input = args
        .next()
        .ok_or_else(|| "jalur berkas .amb dibutuhake".to_string())?;
    let mut output = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-o" | "--output" => {
                let path = args
                    .next()
                    .ok_or_else(|| "jalur output dibutuhake sawise -o".to_string())?;
                output = Some(PathBuf::from(path));
            }
            _ => return Err(format!("argumen '{arg}' ora dingerteni")),
        }
    }
    Ok((input, output))
}

fn cmd_run(input: &Path, program_args: &[String]) -> std::result::Result<(), String> {
    let output = temp_path("exe");
    compile(input, &output)?;
    let status = Command::new(&output)
        .args(program_args)
        .status()
        .map_err(|e| format!("ora bisa nglakokake '{}': {e}", output.display()))?;
    let _ = fs::remove_file(&output);
    if status.success() {
        Ok(())
    } else {
        process::exit(status.code().unwrap_or(1));
    }
}

fn cmd_build(input: &Path, output: Option<&Path>) -> std::result::Result<(), String> {
    let output = output
        .map(Path::to_path_buf)
        .unwrap_or_else(|| default_output(input));
    compile(input, &output)?;
    println!("{}", output.display());
    Ok(())
}

fn cmd_check(input: &Path) -> std::result::Result<(), String> {
    let source = compile_source(input)?;
    let status = cc_command(&[])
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
        .map_err(|e| format!("ora bisa nglakokake compiler C: {e}"))?;
    if status.success() {
        println!("OK: {}", input.display());
        Ok(())
    } else {
        Err("pemeriksaan C gagal".to_string())
    }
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
    let program = load_program(input).map_err(|d: error::Diag| d.render())?;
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

fn compile(input: &Path, output: &Path) -> std::result::Result<(), String> {
    let source = compile_source(input)?;
    let mut child = cc_command(&[])
        .args(["-x", "c", "-", "-o"])
        .arg(output)
        .arg("-lm")
        .stdin(Stdio::piped())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("ora bisa nglakokake compiler C: {e}"))?;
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
        Err(format!("kompilasi C gagal kanggo '{}'", input.display()))
    }
}

fn compile_source(input: &Path) -> std::result::Result<String, String> {
    let program = load_program(input).map_err(|d: error::Diag| d.render())?;
    codegen::generate(&program).map_err(|d: error::Diag| d.render())
}

fn cc_command(extra: &[&str]) -> Command {
    let cc = env::var("CC").unwrap_or_else(|_| "cc".to_string());
    let mut cmd = Command::new(cc);
    cmd.args(["-std=gnu11", "-O2", "-pthread"]);
    cmd.args(extra);
    cmd
}

fn default_output(input: &Path) -> PathBuf {
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("a.out");
    input.with_file_name(stem)
}

fn temp_path(extension: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    env::temp_dir().join(format!("ambalang-{}-{}.{}", process::id(), nanos, extension))
}
