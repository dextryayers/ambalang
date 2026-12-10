# Arsitektur Ambalang

Ambalang minangka compiler basa Javanesque sing ditulis ing Rust, ngasilake C mandiri, lan nyedhiyakake backend WGSL numerik. Runtime inti ditulis ing C11.

## Alur kompilasi

```text
.amb / .sirah
   |
   v
lexer.rs        token, literal, komentar, interpolasi
   |
   v
parser.rs       AST, prioritas, pola, statement, item
   |
   v
program.rs      loader impor, siklus, simbol, paket, urutan modul
   |
   v
types.rs        inferensi lan pengecekan tipe
   |
   v
borrow.rs       aliasing lan umur referensi
   |
   v
optimize.rs     constant folding, cabang mati, identitas aman
   |
   +--> codegen.rs --> C mandiri --> cc --> executable
   |
   +--> wgsl.rs    --> WGSL numerik (subset)
```

`emit-ast` nuduhake AST sawise front-end; `check` nglakokake front-end banjur mriksa C kanthi compiler C.

## Modul utama

| Modul | Tanggung jawab |
| --- | --- |
| `src/lexer.rs` | Token, angka, teks, escape, komentar, interpolasi. |
| `src/parser.rs` | Recursive descent, `MAX_NEST`, desugaring `kecirit`, label, pola. |
| `src/ast.rs` | Node AST lan span diagnostik. |
| `src/program.rs` | Loader modul, resolusi impor, siklus, simbol, paket path. |
| `src/types.rs` | Inferensi tipe, pengecekan, kelas, enum, pola, built-in. |
| `src/borrow.rs` | Borrow checking lan umur referensi. |
| `src/optimize.rs` | Optimasi AST sing ora ngganti semantik. |
| `src/codegen.rs` | Lowering menyang C, metadata kelas/enum, debug hook. |
| `src/wgsl.rs` | Backend WGSL kanggo subset numerik. |
| `src/paket.rs` | Manifest, resolver dependensi path, lockfile. |
| `src/fmt.rs` | Formatter konservatif. |
| `src/sintaks.rs` | Katalog TOML sing disematake lan di-cache. |
| `src/error.rs` | Diagnostik lan cuplikan sumber. |
| `src/main.rs`, `src/cli.rs` | Printah CLI lan presentasi. |
| `runtime/` | Amalgamasi C runtime, nilai, teks, koleksi, async, debug, Python. |
| `grammars/ambalang/` | Grammar TextMate, ekstensi VS Code, DAP adapter, test Node. |
| `packaging/` | Installer Linux, Windows, macOS. |
| `sintaks/` | Cabang katalog sintaks sing unik, dipisah per kategori. |

## Model nilai lan memori

- Nilai runtime diwakili `AmbaValue`, tag + union.
- Heap Ambalang urip sajrone proses; ora ana move semantics utawa GC umum.
- Blok `baku` ngidini pointer mentah `alokasi`, `bebas`, lan `tulis`.
- Referensi normal (`pinjam`, `pinjam muwani`, `referensi`, `alamat`) dicek borrow checker.
- Header `.sirah` nyambungake deklarasi karo implementasi `.amb`.

## Async lan paralel

- `barengan gawe` nggawe fungsi async.
- `enteni` nunggu promise; `janji(x)` mbungkus nilai.
- `gas` ngeksekusi tanpa nunggu.
- `cangkeman { ... }` ngeksekusi saben statement tingkat dhuwur ing thread kapisah, nggabung kabeh, banjur mbalekake kesalahan pisanan.
- Capture lambda minangka nilai; variabel global modul tetep bareng.

## Package manager

`ambalang.toml` nyathet proyek lan dependensi path. `ambalang.lock` nyathet graph sing wis diresolusi. Loader impor nggoleki: path relatif, pustaka std, banjur root dependensi.

## Ekstensi editor

Ekstensi VS Code nyedhiyakake grammar, completion, hover, signature help, outline, folding, go-to-definition, document highlight, document link impor, rename konservatif, quick fix, formatter liwat `ambalang fmt` (uga format-on-save), diagnostics saka compiler, lan DAP debugger.

## Invarian

1. Kabeh jeneng sintaks ing katalog unik.
2. `kategori` TOML padha karo jeneng folder langsung.
3. Status sing ora dingerteni ora valid.
4. Alias `duplikat` kudu duwe `kanonik`.
5. Keyword/builtin `implemented` kudu ana ing `src/lang.rs`.
6. Versi ekstensi, VSIX, lan Cargo padha.
7. Installer ora ngowahi segmen PATH liyane.
8. Backend WGSL nolak fitur sing ora didhukung kanthi diagnostik eksplisit.
