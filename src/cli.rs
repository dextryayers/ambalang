//! Presentasi antarmuka baris printah.
//!
//! Warna mung diaktifake nalika aliran output minangka terminal lan pangguna
//! ora nyetel `NO_COLOR` (utawa `TERM=dumb`). Pesen progres dikirim menyang
//! stderr lan mung katon ing terminal, supaya output sing dipipa tetep resik
//! kanggo skrip lan tes.

use std::env;
use std::io::{IsTerminal, Write};
use std::time::Instant;

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const CYAN: &str = "\x1b[36m";
const GREEN: &str = "\x1b[32m";
const RED: &str = "\x1b[31m";
const MAGENTA: &str = "\x1b[35m";
const BRIGHT_CYAN: &str = "\x1b[1;96m";
const CYAN_DIM: &str = "\x1b[38;5;45m";

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Copy)]
struct Style {
    enabled: bool,
}

impl Style {
    fn detect(stream: impl IsTerminal) -> Self {
        let enabled = stream.is_terminal()
            && env::var_os("NO_COLOR").is_none()
            && env::var("TERM").map_or(true, |term| term != "dumb");
        Style { enabled }
    }

    fn paint(self, code: &str, text: &str) -> String {
        if self.enabled {
            format!("{code}{text}{RESET}")
        } else {
            text.to_string()
        }
    }

    fn bold(self, text: &str) -> String {
        self.paint(BOLD, text)
    }

    fn dim(self, text: &str) -> String {
        self.paint(DIM, text)
    }

    fn accent(self, text: &str) -> String {
        self.paint(CYAN, text)
    }

    fn green(self, text: &str) -> String {
        self.paint(GREEN, text)
    }

    fn red(self, text: &str) -> String {
        self.paint(RED, text)
    }

    fn error(self, text: &str) -> String {
        self.paint("\x1b[1;31m", text)
    }

    fn magenta(self, text: &str) -> String {
        self.paint(MAGENTA, text)
    }

    fn bright(self, text: &str) -> String {
        self.paint(BRIGHT_CYAN, text)
    }

    fn wave(self, text: &str) -> String {
        self.paint(CYAN_DIM, text)
    }
}

#[derive(Clone, Copy)]
pub struct Ui {
    out: Style,
    err: Style,
    progress: bool,
}

impl Ui {
    pub fn detect() -> Self {
        let stderr = std::io::stderr();
        let progress = stderr.is_terminal();
        Ui {
            out: Style::detect(std::io::stdout()),
            err: Style::detect(stderr),
            progress,
        }
    }

    /// Banner AMBALANG kanthi gradasi warna.
    fn banner(&self) {
        let s = self.out;
        println!("{}", s.bright("  ▄▀█ █▀▄▀█ █▄▄ ▄▀█ █   ▄▀█ █▄░█ █▀▀"));
        println!("{}", s.wave("  █▀█ █░▀░█ █▄█ █▀█ █▄▄ █▀█ █░▀█ █▄█"));
        println!(
            "{} {}",
            s.dim(&format!("  ambalang {VERSION}")),
            s.dim("· compiler basa Jawa · C lan WGSL")
        );
        println!("  {}", s.magenta("By AniipID"));
        println!();
    }

    /// Banner bantuan lengkap.
    pub fn help(&self) {
        let s = self.out;
        self.banner();
        println!("{}", s.bold("PANGUUNAAN"));
        println!("  ambalang <printah> [opsi]");
        println!();
        println!("{}", s.bold("PRINTAH"));
        for (name, desc) in [
            ("run", "Kompilasi banjur lakokake program"),
            ("build", "Gawe executable native"),
            ("check", "Priksa front-end lan compiler C"),
            ("fmt", "Format berkas .amb/.sirah"),
            ("emit-c", "Tulisen program C mandiri"),
            ("emit-wgsl", "Tulisen WGSL saka subset numerik"),
            ("emit-ast", "Tulisen AST modul utama"),
            ("repl", "Mlebu ing sesi interaktif"),
            ("new", "Gawe proyek anyar"),
            ("test", "Lakokake berkas *_test.amb"),
            ("paket", "Kelola dependensi path lan lockfile"),
            ("sintaks", "Tampilake katalog sintaks"),
            ("doctor", "Priksa lingkungan lan toolchain"),
            ("version", "Tampilake versi compiler"),
            ("help", "Tampilake pandhuan iki"),
        ] {
            let pad = " ".repeat(10usize.saturating_sub(name.len()));
            println!("  {}{} {}", s.accent(name), pad, desc);
        }
        println!();
        println!("{}", s.bold("BENTUK"));
        for line in [
            "ambalang run [--debug] <berkas.amb> [--] [argumen...]",
            "ambalang build [--debug] <berkas.amb> [-o <output>]",
            "ambalang check <berkas.amb>",
            "ambalang fmt [--check] [--stdout] <berkas|direktori|->...",
            "ambalang emit-c <berkas.amb> [-o <output>]",
            "ambalang emit-wgsl <berkas.amb> [--fungsi <nama>] [-o <output>]",
            "ambalang emit-ast <berkas.amb>",
            "ambalang repl",
            "ambalang new <direktori>",
            "ambalang test [berkas-utawa-direktori...]",
            "ambalang paket <init|tambah|busak|pasang|dhaptar|wit> ...",
            "ambalang sintaks [jeneng]",
        ] {
            println!("  {line}");
        }
        println!();
        println!("{}", s.bold("CONTO"));
        for line in [
            "ambalang run examples/01_halo.amb",
            "ambalang build --debug examples/01_halo.amb -o halo",
            "ambalang emit-c examples/01_halo.amb > program.c",
            "ambalang new proyekku && ambalang run proyekku/main.amb",
        ] {
            println!("  {line}");
        }
        println!();
        println!("{}", s.dim("Mbutuhake compiler C (cc), pthread, lan libm."));
        println!("{}", s.magenta("By AniipID"));
    }

    pub fn version(&self) {
        let s = self.out;
        println!("ambalang {VERSION}  {}", s.magenta("· By AniipID"));
        if s.enabled {
            println!(
                "{}",
                s.dim("compiler basa Jawa · backend C lan WGSL · runtime C11")
            );
        }
    }

    /// Animasi ombak nalika pakaryan suwe. Yen pakaryan rampung kurang saka
    /// 80 ms, ora ana frame sing dicet lan ora ana wektu tambahan.
    pub fn animate<T>(&self, label: &str, work: impl FnOnce() -> T) -> T {
        if !self.progress {
            return work();
        }
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        let style = self.err;
        let label = label.to_string();
        let handle = std::thread::spawn(move || {
            if rx
                .recv_timeout(std::time::Duration::from_millis(80))
                .is_ok()
            {
                return;
            }
            const FRAMES: &[&str] = &[
                "▁▂▃▄▅▆▇█",
                "▂▃▄▅▆▇█▇",
                "▃▄▅▆▇█▇▆",
                "▄▅▆▇█▇▆▅",
                "▅▆▇█▇▆▅▄",
                "▆▇█▇▆▅▄▃",
                "▇█▇▆▅▄▃▂",
                "█▇▆▅▄▃▂▁",
            ];
            let mut i = 0usize;
            loop {
                let frame = FRAMES[i % FRAMES.len()];
                eprint!(
                    "\r\x1b[2K{} {} {}",
                    style.wave(frame),
                    style.accent("›"),
                    style.bold(&label)
                );
                let _ = std::io::stderr().flush();
                i += 1;
                match rx.recv_timeout(std::time::Duration::from_millis(80)) {
                    Ok(()) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                }
            }
            eprint!("\r\x1b[2K");
            let _ = std::io::stderr().flush();
        });
        let result = work();
        let _ = tx.send(());
        let _ = handle.join();
        result
    }

    /// Langkah sing lagi mlaku; mung katon ing terminal.
    pub fn step(&self, verb: &str, subject: &str) {
        if self.progress {
            eprintln!(
                "{} {} {}",
                self.err.accent("›"),
                self.err.bold(verb),
                subject
            );
        }
    }

    pub fn done(&self, started: Instant, detail: Option<&str>) {
        if self.progress {
            let millis = started.elapsed().as_millis();
            let detail = detail.map(|d| format!("  {}", self.err.dim(d)));
            eprintln!(
                "{} {}  {} ms{}",
                self.err.green("✓"),
                self.err.bold("rampung"),
                millis,
                detail.unwrap_or_default()
            );
        }
    }

    pub fn failed(&self, started: Instant) {
        if self.progress {
            eprintln!(
                "{} {}  {} ms",
                self.err.red("✗"),
                self.err.bold("gagal"),
                started.elapsed().as_millis()
            );
        }
    }

    pub fn error(&self, message: &str) {
        let mut stderr = std::io::stderr().lock();
        let _ = writeln!(stderr, "{} {}", self.err.error("error:"), message);
    }

    /// Baris asil siji tes: centhang ijo utawa silang abang.
    pub fn outcome(&self, ok: bool, label: &str, detail: &str) {
        let s = self.out;
        let mark = if ok { s.green("✓") } else { s.red("✗") };
        let detail = if detail.is_empty() {
            String::new()
        } else {
            format!("  {}", s.dim(detail))
        };
        println!("{mark} {label}{detail}");
    }

    pub fn summary(&self, passed: usize, failed: usize) {
        let s = self.out;
        let counts = format!("{passed} lulus, {failed} gagal");
        let counts = if failed == 0 {
            s.green(&counts)
        } else {
            s.red(&counts)
        };
        println!("{}  {counts}", s.bold("asil:"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animate_runs_work_once() {
        let ui = Ui::detect();
        let mut count = 0;
        let result = ui.animate("uji", || {
            count += 1;
            42
        });
        assert_eq!(result, 42);
        assert_eq!(count, 1);
    }
}
