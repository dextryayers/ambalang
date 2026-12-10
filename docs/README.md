# Dokumentasi Ambalang

Folder iki ngemot dokumen teknis sing luwih jero tinimbang README utama. Referensi sintaks lengkap ana ing [`../SYNTAX.md`](../SYNTAX.md).

| Dokumen | Isi |
| --- | --- |
| [`ARCHITECTURE.md`](ARCHITECTURE.md) | Alur compiler, modul, runtime, paket, debugger, lan ekstensi. |
| [`PERFORMANCE.md`](PERFORMANCE.md) | Model eksekusi, memori, optimasi, lan cara ngukur kanthi jujur. |
| [`ROADMAP.md`](ROADMAP.md) | Sing wis rampung, prioritas sabanjure, lan non-goal. |
| [`TOOLING.md`](TOOLING.md) | CLI, formatter, paket, debugger DAP, VSIX, lan packaging. |

Prinsip dokumentasi:

1. Compiler lan test minangka sumber kebenaran; dokumen ora boleh ngluwihi implementasi.
2. Status fitur kudu jelas: `implemented`, `proposed`, `duplikat`, utawa `rejected`.
3. Angka performa mung ditulis yen ana pangukuran sing bisa diulang.
4. Perubahan sintaks kudu nganyari `sintaks/**/*.toml`, `SYNTAX.md`, lan `grammars/ambalang/syntax-data.json`.
