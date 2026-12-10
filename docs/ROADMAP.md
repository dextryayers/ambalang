# Roadmap

Roadmap iki urip bebarengan karo kode. Status sing ditulis ing kene kudu cocog karo implementasi lan test.

## Wis ana ing 0.1.27

- Compiler Rust menyang C mandiri lan backend WGSL numerik.
- Type inference lokal, borrow checker, kelas, enum, pola, modul, `.sirah`.
- Runtime C11 kanthi teks, koleksi, async, Python bridge, lan debug hook.
- Formatter `ambalang fmt`.
- Package manager path dependency + lockfile.
- DAP debugger dhasar: breakpoint, step/continue, local variables, evaluate nama variabel.
- Optimizer AST: constant folding, cabang mati, identitas aman.
- Katalog sintaks deklaratif kanthi 121 cabang unik.
- Ekstensi VS Code: completion, hover, signature help, outline, folding, quick fix, formatter, diagnostics, debugger.
- Installer Linux, Windows, macOS saka siji source.

## Prioritas sabanjure

| Prioritas | Pakaryan | Alasan |
| ---: | --- | --- |
| 1 | LSP lengkap | Siji engine kanggo kabeh editor, ngilangi duplikasi JS/Rust. |
| 2 | `stepOut` lan `pause` DAP | Nglengkapi debugger tanpa ngganti arsitektur. |
| 3 | Registry paket + semver resolution | Path dependency mung wiwitan. |
| 4 | WGSL array/struct/workgroup memory | Nggedhekake diferensiasi GPU. |
| 5 | IR + verifier + optimization passes | Fondasi performa tanpa ngrusak codegen C. |
| 6 | Generik / monomorphization | Fitur basa tingkat lanjut sing diminta pangguna. |
| 7 | Shared mutable capture | Nglengkapi closure lan async. |
| 8 | Package signing / notarization | Distribusi Windows/macOS sing luwih dipercaya. |
| 9 | ARM64 Windows, armv7 Linux, macOS `.pkg` ing CI matriks | Dhukungan platform sing isih kurang toolchain lokal. |

## Non-goal saiki

- Ngaku produksi kanggo aplikasi gedhe.
- Ngganti C/C++ ing sistem embedded.
- GPU pipeline runtime lengkap (saiki mung emit WGSL).
- Nggarap angka benchmark tanpa pangukuran.

## Cara nyumbang

Deleng [`../CONTRIBUTING.md`](../CONTRIBUTING.md), banjur pilih siji entri roadmap sing bisa diuji kanthi lengkap. Aja nambah scaffolding kosong.
