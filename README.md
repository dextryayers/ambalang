<p align="center">
  <img src="public/logo.png" alt="Ambalang logo" width="650">
</p>

<h1 align="center">Ambalang</h1>

<p align="center">
  <em>A Javanesque programming language with its own grammar, static type inference,
  borrow-inspired memory safety, and C and WGSL backends.</em>
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="SYNTAX.md">Full syntax guide</a> ·
  <a href="docs/README.md">Technical docs</a> ·
  <a href="#syntax-reference">Syntax</a> ·
  <a href="#type-system">Types</a> ·
  <a href="#memory-and-borrowing">Memory</a> ·
  <a href="#standard-library">Standard library</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#what-changed-in-0127">0.1.27</a> ·
  <a href="#meme-gallery">Memes</a>
</p>

---

> **Status:** early-stage compiler and runtime, version **0.1.27**. Ambalang is
> suitable for language experiments, compiler research, tooling, and small
> programs. It is not yet production-ready for large applications.

> **Disclaimer:** Ambalang is a hobby project ("projek gabut") built for fun,
> learning, and experimentation. It is not a commercial product and is not
> affiliated with any institution. It contains no vulgar, sexual,
> pornographic, or hateful material, and none is welcome in the project, its
> documentation, or its community. The goal is to build something pleasant and
> useful, not something ugly or harmful. Be kind to other contributors.

## Why Ambalang?

Ambalang explores a simple question: can a language feel culturally distinct
without sacrificing the properties programmers expect from a serious tool?

Its answer is a small, statically checked language with:

- a **minimal reserved vocabulary** and user-shadowable built-ins;
- an **unambiguous grammar** with no hyphen-fused keywords;
- **local type inference** instead of mandatory annotations;
- **borrow-checked references** and explicit opt-in for raw pointers;
- a **self-contained C backend** and a **numeric WGSL backend**;
- a runtime and compiler that are easy to read, test, and extend;
- **installers for Linux, Windows, and macOS** built from one source tree.

The name and vocabulary are inspired by Javanese. The implementation does not
depend on C for its syntax: Ambalang has its own lexer, parser, AST, precedence
rules, module loader, type checker, and borrow checker.

## At a Glance

| Property | Value |
| --- | --- |
| Version | 0.1.27 |
| Compiler | Rust (edition 2021) |
| Runtime | C11 with pthreads and libm |
| Native backend | C, compiled with `cc`/`gcc`/`clang` |
| GPU backend | WGSL for a numeric compute subset |
| Typing | Static checking with inference and gradual `Unknown` |
| Memory model | Process-lifetime heap values, borrow-checked references, raw pointers only in `baku` |
| Module system | Packages, imports, aliases, exports, cycle detection |
| Standard library | **84 embedded Ambalang modules** |
| Python interop | Optional `py_*` bridge to the real CPython runtime |
| Object model | Classes, inheritance, constructors, access modifiers, nominal enums |
| Declarations | Functions with defaults and varargs, lambdas, classes, enums, type aliases, `:=` |
| Ergonomics | `${...}` interpolation, REPL, project scaffold, test runner, AST dump, debug builds |
| Control flow | `nek`/`lekora`/`nekora`, `muter`, `nganti`, `coli`, `cocok`, labeled loops |
| Error handling | `coba` / `tangkep` / `akhir`, `ambyar`, `mumet`, `gas`, `wis` |
| Concurrency | Promise values backed by pthreads |
| Platforms | Linux (x86_64, i686, aarch64, armv7), Windows (x86_64, i686, aarch64), macOS (arm64, x86_64) |
| Tests | 105 automated tests plus cross-compilation and sanitizer audits |
| License | MIT |

## What Changed in 0.1.27

0.1.27 is a portability, safety, performance, and packaging release. It keeps
the same language surface while making the implementation much more mature.

### Runtime portability

- A dedicated portability layer (`runtime/include/ambalang/platform.h`,
  `runtime/src/platform.c`) now owns every OS/CRT difference.
- POSIX/GNU-only calls were replaced with portable equivalents: `memmem`,
  `getline`, `setenv`, `access`, `chdir`, `getpid`, wall-clock time, and sleep.
- Windows uses UTF-8 to UTF-16 conversion plus the wide-character CRT
  (`_wfopen`, `_wremove`, `_waccess`, `_wchdir`, `_wgetcwd`, `_wputenv_s`,
  `_wsystem`, `_wpopen`), so non-ASCII paths and commands work.
- `runtime/include/ambalang/runtime.h` no longer includes `<unistd.h>`
  unconditionally, so Windows toolchains without it still compile.

### Concurrency and memory safety

- The random-number state is `_Thread_local`; concurrent async tasks can call
  `acak()` without a data race.
- Promise state is read under its mutex, and a failed promise no longer resets
  its failure flag from another thread.
- Size arithmetic is overflow-checked in text buffers, arrays, maps, string
  concatenation, pointers, and allocation helpers (`amba_size_add`,
  `amba_size_mul`).
- Object maps now carry an FNV-1a hash index while preserving insertion order
  for iteration. A 200k-lookup benchmark dropped from **1214 ms to 47 ms**
  (about 26x).
- The recursive-descent parser has a nesting limit of 512, producing a clean
  diagnostic instead of a stack overflow. The limit covers nested blocks,
  expressions, patterns, interpolation, postfix chains (`a.b.c`, calls,
  indexing), prefix chains, and left-deep operator/assignment chains, not just
  delimiters. The compiler engine runs on a dedicated thread with an explicit
  stack budget, so malformed input fails with a diagnostic instead of aborting
  the process on any platform.
- The lexical borrow checker shares per-module global tables instead of
  rescanning every module item for each function, keeping checking linear in
  module size; function and method bodies are checked by reference, not cloned.

### Language surface

- **Ternary expression:** `nek kondisi { nilai } nekora { nilai }` works in
  every expression position. The WGSL backend lowers numeric branches to
  `select`.
- **Comprehensions:** `[expr coli x ing xs nek guard]` builds arrays and
  `{k: v coli k, v ing o}` builds objects, following the existing `coli`
  iteration rules.
- **`nganggo` (with):** `nganggo x = expr { ... }` calls `x.mlebu()` and
  guarantees `x.metu()` through `coba`/`akhir`, including when the body throws.
- **Lambdas and closures:** `gawe (x: angka): angka { ... }` is an expression
  with a function type. Values can be stored, passed, returned, and called.
  Outer locals are captured **by value** at creation time.

### Standard library and tooling

- The standard library grew from 61 to **84 modules**, including `sha256`, `utf8`, `xml`,
  `yaml_lite`, `deque`, `bst`, `bloom`, `ordered_map`, `bigint`,
  `kombinatorik`, `matrix_ext`, `base58`, `ini`, `html`, `http`, `dijkstra`,
  `backtracking`, `bit`, `buffer`, `tempfile`, `platform`, `terminal`, and
  `bench`.
- The std registry is generated automatically by `build.rs` from `std/`, so a
  new module needs no Rust registry edit. Lookup uses binary search.
- `std/KATALOG.md` is generated by `tools/stdlib-index.sh`.
- `tools/stdlib-check.sh` imports and checks every embedded module.
- `bench/run.sh` measures runtime performance on the same machine.

### Installers

- 16 artifacts are produced: `.deb` (amd64/arm64/i386), `.rpm`
  (x86_64/aarch64/i686), `.tar.gz`, `.AppImage`, Windows `.exe`/`.msi`
  (x86_64/i686), and macOS `.dmg` (arm64/x86_64).
- `.dmg` can now be built on Linux: `packaging/macos/udif.py` writes a valid
  UDIF container (data fork, XML `blkx` plist, `koly` trailer, CRC32).
- `packaging/build-all.sh` regenerates every supported package in one command.
- Versions come from `Cargo.toml` through `packaging/version.sh`; no script
  hardcodes a release number.

### Verification performed for this release

- `cargo test --release`: **105 tests pass**, zero compiler warnings.
- AddressSanitizer + UndefinedBehaviorSanitizer: **0 findings** across all
  examples and an async/allocation stress program.
- ThreadSanitizer: **0 data races** on the async stress program.
- Every example cross-compiles to Windows (MinGW-w64) and macOS (Zig as the
  cross-linker).
- Windows installer payloads are byte-identical to the built target binaries.
- `.dmg` files are round-tripped with `dmg2img`, mounted as HFS+, and checked
  for the correct Mach-O architecture.

## Requirements

- **Rust:** stable toolchain with edition 2021 support. Tested with Rust 1.85.
- **C compiler:** GCC or Clang with GNU C11 support: `cc` on Linux and macOS,
  MinGW-w64 `gcc` or `clang` on Windows.
- **System libraries:** pthreads, libm, and libdl on Linux. macOS provides
  pthreads and libm through libSystem; Windows uses winpthreads from MinGW-w64.
- **Python (optional):** a CPython 3 shared library (`libpython3.x.so`,
  `libpython3.x.dylib`, or `python3xx.dll`) enables the `py_*` bridge.
- **Platform:** Linux, macOS, and Windows as listed above.

On Debian or Ubuntu:

```sh
sudo apt install build-essential
# optional, for the Python bridge:
sudo apt install python3
```

On macOS:

```sh
xcode-select --install
```

On Windows, install Rust from <https://rustup.rs> and MinGW-w64 (for example
through MSYS2: `pacman -S mingw-w64-x86_64-gcc`, or LLVM-MinGW), then make sure
`gcc` or `clang` is on `PATH`.

No external Rust crates are required.

## Installation

### From source

```sh
git clone <repository-url> ambalang
cd ambalang
./install.sh
```

`install.sh` builds the release binary and installs it to
`/usr/bin/ambalang`. If the directory is not writable, it uses `sudo`
automatically. Other modes:

```sh
./install.sh --user             # ~/.local/bin
./install.sh --bin-dir "$HOME/bin"
```

Uninstall with the matching location:

```sh
./uninstall.sh                  # /usr/bin
./uninstall.sh --user           # ~/.local/bin
./uninstall.sh --bin-dir "$HOME/bin"
```

`uninstall.sh` verifies that the file is really gone and reports any other
`ambalang` found on `PATH`.

### Native installers

| OS | Format | Build command |
| --- | --- | --- |
| Linux | `.deb` | `packaging/linux/build-deb.sh amd64` |
| Linux | `.rpm` | `packaging/linux/build-rpm.sh` |
| Linux | `.tar.gz` | `packaging/linux/build-tarball.sh linux x86_64` |
| Linux | `.AppImage` | `packaging/linux/build-appimage.sh x86_64` |
| Linux (Arch) | `PKGBUILD` | `cd packaging/linux && makepkg -si` |
| Linux (Alpine) | `APKBUILD` | `abuild -r` |
| Windows | `.exe` (NSIS) | `packaging/windows/build-nsis.sh x86_64` |
| Windows | `.exe` (Inno Setup) | `packaging/windows/build.ps1 -Arch x86_64` |
| Windows | `.msi` (wixl) | `packaging/windows/build-wixl.sh x86_64` |
| Windows | `.msi` (WiX) | `packaging/windows/build.ps1 -Arch x86_64` |
| macOS | `.dmg` | `packaging/macos/build-dmg.sh arm64` |
| macOS | `.pkg` | `packaging/macos/build-pkg.sh arm64` |
| macOS | Homebrew | `brew install --build-from-source packaging/macos/ambalang.rb` |

All artifacts land in `dist/`. The full 0.1.27 set:

```text
ambalang-0.1.27-linux-x86_64.tar.gz
ambalang-0.1.27-linux-i686.tar.gz
ambalang-0.1.27-linux-aarch64.tar.gz
ambalang-0.1.27-linux-x86_64.AppImage
ambalang_0.1.27-1_amd64.deb
ambalang_0.1.27-1_i386.deb
ambalang_0.1.27-1_arm64.deb
ambalang-0.1.27-1.x86_64.rpm
ambalang-0.1.27-1.i686.rpm
ambalang-0.1.27-1.aarch64.rpm
ambalang-0.1.27-windows-x86_64-setup.exe
ambalang-0.1.27-windows-i686-setup.exe
ambalang-0.1.27-windows-x86_64.msi
ambalang-0.1.27-windows-i686.msi
ambalang-0.1.27-macos-arm64.dmg
ambalang-0.1.27-macos-x86_64.dmg
```

Install examples:

```sh
sudo dpkg -i dist/ambalang_0.1.27-1_amd64.deb
sudo rpm -i dist/ambalang-0.1.27-1.x86_64.rpm
```

`packaging/build-all.sh` regenerates every package for which a binary and
toolchain are present. `.pkg` still requires macOS because `pkgbuild` and the
Apple SDK are macOS-only; `.dmg` does not.

## Quick Start

Create `hello.amb`:

```amb
omong("Halo, ambalang!")
```

Run it:

```sh
ambalang run hello.amb
```

```text
Halo, ambalang!
```

Build a native executable:

```sh
ambalang build hello.amb -o hello
./hello
```

Inspect the generated C:

```sh
ambalang emit-c hello.amb > hello.c
```

Generate WGSL from a numeric function:

```sh
ambalang emit-wgsl examples/12_wgsl.amb --fungsi tambah
```

## Command Surface

```text
ambalang run [--debug] <berkas.amb> [--] [argumen...]
ambalang build [--debug] <berkas.amb> [-o <output>]
ambalang check <berkas.amb>
ambalang fmt [--check] [--stdout] <berkas|direktori|->...
ambalang emit-c <berkas.amb> [-o <output>]
ambalang emit-wgsl <berkas.amb> [--fungsi <nama>] [-o <output>]
ambalang emit-ast <berkas.amb>
ambalang repl
ambalang new <direktori>
ambalang test [berkas-utawa-direktori...]
ambalang paket <init|tambah|busak|pasang|dhaptar|wit> ...
ambalang doctor
ambalang version
ambalang help
```

| Command | Purpose |
| --- | --- |
| `run` | Compiles to a temporary executable and runs it. Arguments after `--` are forwarded to the program. |
| `build` | Produces an executable next to the source, or at `-o`. |
| `check` | Runs the front end, then checks the generated C with the C compiler. |
| `fmt` | Formats `.amb`/`.sirah` files in place, or checks them with `--check`. |
| `emit-c` | Writes the self-contained C program to stdout or a file. |
| `emit-wgsl` | Emits WGSL for the supported numeric subset. `--fungsi` selects one entry point. |
| `emit-ast` | Dumps the parsed AST of the main module. |
| `repl` | Interactive session; declarations persist, expressions print their value. |
| `new` | Scaffolds a runnable project directory with `main.amb`. |
| `test` | Runs every `*_test.amb` under the given paths (or the working directory). |
| `paket` | Manages path dependencies, resolves the dependency graph, and writes `ambalang.lock`. |
| `doctor` | Reports platform, C compiler, Python library, std module count, and executable path. |
| `version` | Prints the compiler version. |
| `help` | Prints command help. |

`--debug` (or `-g`) compiles the generated C with `-O0 -g
-fno-omit-frame-pointer` and debugger hooks instead of `-O2`.

`ambalang paket` keeps local path dependencies in `ambalang.toml` and writes
the resolved graph to `ambalang.lock`. Import resolution searches dependency
roots, so a module can import `"lib/kotak.amb"` without copying files:

```sh
ambalang paket init
ambalang paket tambah lib ../lib
ambalang paket pasang
ambalang paket wit
```

The C backend honors `CC`:

```sh
CC=clang ambalang build hello.amb
```

The CLI colors output only when the stream is a terminal. `NO_COLOR=1`
disables color explicitly.

## Syntax Cheat Sheet

Ringkasan saben unsur sintaks. Referensi rinci ana ing
[Syntax Reference](#syntax-reference) ing ngisor iki.

> **Panduan lengkap:** [SYNTAX.md](SYNTAX.md) - kabeh cabang sintaks,
> level Awal nganti Extreme, tabel per syntax, operator, tipe, built-in,
> pola, modul, memori, async, Python bridge, WGSL, lan tooling.

### Variabel lan nilai

| Konsep | Ambalang | Conto |
| --- | --- | --- |
| Variabel mutable | `muwani` | `muwani x = 1` |
| Variabel immutable | `saklek` | `saklek pi = 3.14` |
| Deklarasi singkat | `:=` | `y := 2` |
| Anotasi tipe | `:` | `muwani n: angka = 1` |
| Assignment | `=` | `x = 3` |
| Assignment gabungan | `+=` `-=` `*=` `/=` `%=` | `x += 1` |
| Destrukturisasi larik | `muwani [a, b] = xs` | `muwani [a, b] = [1, 2]` |
| Destrukturisasi objek | `muwani {k: x} = o` | `muwani {jeneng: j} = user` |
| Bener / salah | `iyo` / `ora` | `muwani aktif = iyo` |
| Nilai kosong | `kosong` | `muwani data = kosong` |

### Tipe bawaan

| Konsep | Ambalang | Conto |
| --- | --- | --- |
| Integer | `angka` | `muwani n: angka = 1` |
| Pecahan | `desimal` | `muwani d: desimal = 1.5` |
| Teks | `teks` | `muwani s: teks = "halo"` |
| Boolean | `logika` | `muwani b: logika = iyo` |
| Larik | `larik` | `muwani xs: larik = [1, 2]` |
| Objek | `objek` | `muwani o: objek = {a: 1}` |
| Null / unit | `kosong` | `muwani z: kosong = kosong` |
| Promise | `janji` | `muwani p: janji = janji(1)` |
| Pointer mentah | `penunjuk` | mung ing `baku` |
| Referensi pinjaman | `pinjaman` | `muwani r: pinjaman = pinjam x` |

### Literal lan koleksi

| Konsep | Ambalang | Conto |
| --- | --- | --- |
| Integer desimal | digit | `42`, `1_000` |
| Integer heksadesimal | `0x` | `0xFF_00` |
| Integer biner | `0b` | `0b1010` |
| Desimal | `.` / `e` | `3.14`, `1e6`, `2.5e-2` |
| Teks | `"..."` utawa `'...'` | `"halo"`, `'halo'` |
| Interpolasi teks | `${...}` | `"Halo, ${jeneng}"` |
| Larik | `[...]` | `[1, 2, 3]` |
| Objek | `{kunci: nilai}` | `{a: 1, b: 2}` |
| Range eksklusif | `..` | `0..5` |
| Range inklusif | `..=` | `0..=5` |
| Akses indeks | `[...]` | `xs[0]`, `o["k"]` |
| Slice | `[a..b]` | `xs[1..3]`, `xs[..=1]`, `xs[2..]` |
| Akses anggota | `.` | `o.jeneng`, `k.suara()` |

### Kontrol alur

| Konsep | Ambalang | Conto |
| --- | --- | --- |
| If | `nek` | `nek x > 0 { ... }` |
| Else if | `lekora` | `lekora x == 0 { ... }` |
| Else | `nekora` | `nekora { ... }` |
| While | `muter` | `muter i < 5 { i += 1 }` |
| Do-until | `nganti` | `nganti i >= 3 { i += 1 }` |
| For-each | `coli` | `coli x ing xs { ... }` |
| For-each karo indeks | `coli i, x ing xs` | `coli i, x ing xs { ... }` |
| Iterasi range | `coli n ing 1..=3` | `coli n ing 1..=3 { ... }` |
| Break | `mandek` | `mandek` |
| Continue | `skip` | `skip` |
| Break berlabel | `mandek ing label` | `mandek ing luar` |
| Continue berlabel | `skip ing label` | `skip ing dalam` |
| Label loop | `label:` | `luar: coli i ing 0..3 { ... }` |
| Return | `balek` | `balek nilai` |
| Exit program | `wis` | `wis 1` |
| Fire-and-forget | `gas` | `gas kerja()` |
| Match | `cocok` | `cocok x { ... }` |
| Case | `nalika` | `nalika 1 { ... }` |
| Default match | `nekora` | `nekora { ... }` |
| With / scope guard | `nganggo` | `nganggo r = buka() { ... }` |

### Fungsi lan lambda

| Konsep | Ambalang | Conto |
| --- | --- | --- |
| Fungsi | `gawe` | `gawe f(a: angka): angka { balek a }` |
| Fungsi async | `barengan gawe` | `barengan gawe kerja() { ... }` |
| Lambda | `gawe (...) { ... }` | `muwani f = gawe (x) { balek x * 2 }` |
| Parameter default | `= nilai` | `gawe f(a: angka = 10)` |
| Parameter variadic | `...nama: tipe` | `gawe f(...xs: angka)` |
| Argumen bernama | `nama: nilai` | `f(a: 1)` |
| Await | `enteni` | `muwani asil = enteni p` |
| Bungkus promise | `janji` | `janji(5)` |

### Kelas lan OOP

| Konsep | Ambalang | Conto |
| --- | --- | --- |
| Kelas | `golongan` | `golongan Kewan { ... }` |
| Warisan | `warisan` | `golongan Kucing warisan Kewan` |
| Akses publik | `umum` | `umum muwani jeneng = ""` |
| Akses privat | `pribadi` | `pribadi muwani kunci = 1` |
| Akses terlindungi | `terlindungi` | `terlindungi gawe bantu()` |
| Konstruktor | `gawe anyar` | `umum gawe anyar(n: teks)` |
| Instansiasi | `anyar` | `anyar Kucing("Tom")` |
| Objek saiki | `iki` | `iki.jeneng` |
| Parent / super | `turunan` | `turunan(jeneng)` |

### Enum lan tipe

| Konsep | Ambalang | Conto |
| --- | --- | --- |
| Enum | `pilihan` | `pilihan Warna { Abang, Ijo }` |
| Varian enum | `Nama.Varian` | `Warna.Ijo` |
| Alias tipe | `tipe` | `tipe Id = angka` |

### Modul lan impor

| Konsep | Ambalang | Conto |
| --- | --- | --- |
| Paket modul | `paket` | `paket math` |
| Ekspor | `ekspor` | `ekspor gawe pinggih()` |
| Impor | `gawe "path"` | `gawe "pustaka/math.amb" minangka m` |
| Impor lama | `impor "path"` | `impor "pustaka/math.amb" minangka m` |
| Alias | `minangka` | `gawe "std/json.amb" minangka j` |
| Impor Python | `rodok` | `rodok json minangka j` |
| Header | `.sirah` | `gawe "sapa.sirah" minangka s` |

### Kesalahan

| Konsep | Ambalang | Conto |
| --- | --- | --- |
| Try | `coba` | `coba { ... }` |
| Catch | `tangkep` | `tangkep e { ... }` |
| Finally | `akhir` | `akhir { ... }` |
| Lempar error | `ambyar` | `ambyar("rusak")` |
| Error fatal | `mumet` | `mumet("mandheg")` |

### Memori lan pointer

| Konsep | Ambalang | Conto |
| --- | --- | --- |
| Pinjam biasa | `pinjam` | `muwani p = pinjam x` |
| Pinjam mutable | `pinjam muwani` | `muwani p = pinjam muwani x` |
| Alamat mentah | `alamat` | `alamat x` |
| Dereferensi | `referensi` | `referensi p` |
| Tulis liwat pointer | `tulis` | `tulis(p, 20)` |
| Alokasi mentah | `alokasi` | `alokasi(16)` |
| Bebas memori | `bebas` | `bebas(p)` |
| Blok pointer mentah | `baku` | `baku { ... }` |

### Operator

| Konsep | Operator | Catatan |
| --- | --- | --- |
| Aritmetika | `+ - * / % **` | angka; `/` integer memotong |
| Gabung teks | `+` | yen salah siji teks |
| Gabung larik | `+` | larik + larik |
| Perbandingan | `== != < <= > >=` | angka utawa teks |
| Logika | `&& \|\| !` | butuh `logika` |
| Bitwise | `& \| ^ << >> ~` | integer |
| Keanggotaan | `ing` | larik, teks, objek |
| Range | `..` `..=` | dadi nilai larik |
| Pipe | `\|>` | nilai dilebokake minangka argumen kapisan |
| Cast | `as` | `"42" as angka` |
| Tipe saka | `opo` | `opo 42` → `"angka"` |
| Assignment | `=` `+=` `-=` `*=` `/=` `%=` | target bisa di-assign |

### Daftar cepat konsep → tembung

| Basa Inggris / Indonesia | Ambalang |
| --- | --- |
| variable | `muwani` |
| destructuring | `muwani [a, b] = xs` |
| constant | `saklek` |
| function | `gawe` |
| lambda | `gawe (...)` |
| class | `golongan` |
| enum | `pilihan` |
| type alias | `tipe` |
| if / else if / else | `nek` / `lekora` / `nekora` |
| while | `muter` |
| do-until | `nganti` |
| for each | `coli` |
| in | `ing` |
| break / continue | `mandek` / `skip` |
| return | `balek` |
| match / case | `cocok` / `nalika` |
| try / catch / finally | `coba` / `tangkep` / `akhir` |
| throw / fatal | `ambyar` / `mumet` |
| import / export / package | `gawe` / `ekspor` / `paket` |
| as / alias | `as` / `minangka` |
| async / await | `barengan` / `enteni` |
| new / this / super | `anyar` / `iki` / `turunan` |
| borrow / mutable borrow | `pinjam` / `pinjam muwani` |
| raw block | `baku` |
| exit | `wis` |

## Syntax Reference

This section lists the Ambalang syntax element by element. Keywords are
Javanese; identifiers and string contents are free-form.

### 1. Source text

Ambalang source is UTF-8 text. Whitespace is insignificant except as a
separator. Statements are separated by newlines, blocks, or optional
semicolons.

### 2. Comments

```amb
// line comment
# also a line comment
/* block
   comment */
```

### 3. Statement separators and semicolons

Semicolons are **optional everywhere**. They may be omitted entirely:

```amb
muwani x = 1
muwani y = 2
omong(x + y)
```

The only place a semicolon is significant is a body-less declaration in a
`.sirah` header:

```amb
gawe f(a: angka): angka;
```

### 4. Identifiers

Identifiers start with a letter or `_` and continue with letters, digits, or
`_`. Javanese words are ordinary identifiers. Built-in names and type names are
**not** reserved and may be shadowed:

```amb
muwani dawa = 5      // valid: shadows the built-in dawa
```

### 5. Reserved keywords

Only words required by the grammar are reserved.

| Group | Keywords |
| --- | --- |
| Declarations/modules | `muwani` `saklek` `gawe` `golongan` `tipe` `pilihan` `impor` `rodok` `ekspor` `paket` `minangka` `as` `barengan` |
| Classes | `warisan` `umum` `pribadi` `terlindungi` `anyar` `iki` `turunan` |
| Control flow | `nek` `lekora` `nekora` `muter` `coli` `ing` `nganti` `mandek` `skip` `balek` `cocok` `nalika` `nganggo` `gas` `wis` |
| Errors | `coba` `tangkep` `akhir` `ambyar` `mumet` |
| Expressions/memory | `iyo` `ora` `kosong` `opo` `enteni` `janji` `alamat` `referensi` `pinjam` `baku` |

### 6. Integer literals

Decimal digits, hexadecimal `0x`, or binary `0b`, with optional `_`
separators:

```amb
muwani umur = 20
muwani gedhe = 1_234_567_890
muwani hex = 0xFF_00
muwani biner = 0b1010_0110
```

Integers are signed 64-bit values. A literal outside that range is a compile
error.

### 7. Decimal literals

A decimal point (only when followed by a digit) and/or an exponent:

```amb
muwani pi = 3.14
muwani setengah = 0.5
muwani yuta = 1e6
muwani cilik = 2.5e-2
muwani longgar = 1_000.25
```

`1..2` is a range, not a malformed decimal, because the dot is only part of a
number when a digit follows it.

### 8. Text literals

Both quote styles are accepted and behave the same:

```amb
muwani a = "teks"
muwani b = 'teks uga'
```

Complete escape set:

| Escape | Meaning |
| --- | --- |
| `\n` | newline |
| `\r` | carriage return |
| `\t` | tab |
| `\b` | backspace |
| `\f` | form feed |
| `\0` | NUL |
| `\\` | backslash |
| `\'` | single quote |
| `\"` | double quote |
| `\$` | literal dollar sign |
| `\xNN` | code point U+00NN from exactly two hex digits |
| `\u{...}` | Unicode code point from 1-6 hex digits |

```amb
omong("baris siji\nbaris loro")
omong("\x1b[31mabang\x1b[0m")
omong("\u{2764} ambalang")
```

An unknown escape is a compile error.

### 9. Text interpolation

Both quote styles interpolate `${...}`:

```amb
muwani jeneng = "Amba"
muwani skor = 7
omong("Halo, ${jeneng}! Skor: ${skor + 1}")
```

`\$` writes a literal dollar sign. An empty `${}` is a compile error.

### 10. Boolean and null literals

```amb
muwani ya = iyo
muwani tidak = ora
muwani kosong_aja = kosong
```

### 11. Array literals

```amb
muwani xs = [1, 2, 3]
muwani kosong_larik = []
muwani campur = [1, "loro", iyo]
```

### 12. Object literals

```amb
muwani o = {jeneng: "Amba", umur: 3}
omong(o.jeneng)
omong(o["umur"])
o.umur = 4
```

### 13. Ranges

```amb
0..5      // eksklusif
0..=5     // inklusif
coli i ing 1..=3 { omong(i) }
```

### 14. Mutable binding: `muwani`

```amb
muwani x = 1
x = 2
muwani skor: desimal = 3.5
```

### 15. Immutable binding: `saklek`

```amb
saklek jeneng = "Amba"
```

`saklek` requires an initializer.

### 16. Short declaration: `:=`

```amb
umur := 20       // mutable, inferred
```

### 17. Assignment and compound assignment

```amb
x = 10
x += 1
x -= 2
x *= 3
x /= 4
x %= 5
```

Array and object elements are assignable:

```amb
xs[0] = 9
o["kunci"] = "nilai"
```

### 18. Operators and precedence

Lowest to highest:

| Level | Operators | Notes |
| --- | --- | --- |
| 1 | `=` `+=` `-=` `*=` `/=` `%=` | right associative |
| 2 | `\|>` | pipe into a call |
| 3 | `..` `..=` | range |
| 4 | `\|\|` | logical or |
| 5 | `&&` | logical and |
| 6 | `\|` | bitwise or |
| 7 | `^` | bitwise xor |
| 8 | `&` | bitwise and |
| 9 | `==` `!=` | equality |
| 10 | `<` `<=` `>` `>=` `ing` | comparison and membership |
| 11 | `<<` `>>` | shifts |
| 12 | `+` `-` | additive |
| 13 | `*` `/` `%` | multiplicative |
| 14 | `-x` `+x` `!x` `~x` `pinjam x` `pinjam muwani x` `alamat x` `referensi x` `opo x` `enteni x` `janji x` | unary prefixes |
| 15 | `x ** y` | power, right associative |
| 16 | `f(...)` `x.y` `x[i]` `x[a..b]` | postfix |

### 19. Grouping and calls

```amb
muwani asil = (1 + 2) * 3
omong("halo")
omong("a", 1, iyo)
```

### 20. Named arguments

```amb
gawe pesen(isi: teks, tingkat: teks = "info"): teks {
    balek "[${tingkat}] ${isi}"
}
omong(pesen(isi: "mlaku", tingkat: "debug"))
omong(pesen(isi: "halo"))
```

Named arguments work for top-level functions and Python calls. Class methods
are positional.

### 21. Member access

```amb
o.jeneng
k.suara()
iki.field
```

### 22. Indexing and slicing

```amb
xs[0]
o["kunci"]
s[1..3]
xs[..=1]
xs[2..]
```

### 23. Pipe

```amb
"  Amba  " |> trim |> gedhe
```

### 24. Membership: `ing`

```amb
2 ing xs
"mul" ing "ambalang"
"kunci" ing o
```

### 25. Cast and type-of

```amb
muwani n = "42" as angka
muwani d = 7 as desimal
omong(opo 42)
```

### 26. Constructor call

```amb
muwani k = anyar Kucing("Tom", "abu")
```

### 27. Borrow and pointer expressions

```amb
pinjam x
pinjam muwani x
alamat x
referensi p
tulis(p, 20)
alokasi(16)
bebas(p)
```

### 28. Await and promise

```amb
muwani asil = enteni p
muwani q = janji(5)
```

### 29. Expression statements

Any expression can be a statement:

```amb
1 + 2
omong("dijalankan amarga efek samping")
```

### 30. Blocks

```amb
{
    muwani x = 1
    omong(x)
}
```

### 31. Conditional: `nek` / `lekora` / `nekora`

```amb
nek x > 10 {
    omong("gedhe")
} lekora x > 5 {
    omong("sedhengan")
} nekora {
    omong("cilik")
}
```

### 32. While loop: `muter`

```amb
muter i < 5 {
    i += 1
}
```

### 33. Do-until loop: `nganti`

```amb
nganti i >= 3 {
    i += 1
}
```

### 34. For-each loop: `coli`

```amb
coli x ing [10, 20, 30] {
    omong(x)
}
coli i, x ing [10, 20, 30] {
    omong(i + ": " + x)
}
coli n ing 1..=3 {
    omong(n)
}
```

`coli` iterates arrays, text, objects (keys), and ranges.

### 35. Labeled loops

```amb
luar: coli i ing 0..3 {
    dalam: coli j ing 0..3 {
        nek j == 1 { skip ing dalam }
        nek i == 2 { mandek ing luar }
        omong(i + "," + j)
    }
}
```

### 36. Break and continue

```amb
mandek
skip
mandek ing label
skip ing label
```

### 37. Return

```amb
balek
balek nilai
```

### 38. Fire-and-forget: `gas`

`gas` evaluates an expression without waiting for its result. With an async
call it starts the task and drops the promise:

```amb
gas kerja(21)
```

### 39. Exit: `wis`

```amb
wis          // exit 0
wis 2        // exit 2
```

### 40. Pattern matching: `cocok` / `nalika`

```amb
cocok x {
    nalika 1 {
        omong("siji")
    }
    nalika 2, 3 {
        omong("loro utawa telu")
    }
    nalika kosong {
        omong("kosong")
    }
    nekora {
        omong("liya")
    }
}
```

Patterns support literals, array destructuring, object destructuring, enum
variants, bindings, and guards:

```amb
cocok nilai {
    nalika [a, b] {
        omong("loro: " + a + ", " + b)
    }
    nalika {jeneng: j, umur: u} {
        omong(j + "=" + u)
    }
    nalika n nek n > 10 {
        omong("gedhe " + n)
    }
    nalika n {
        omong("kecil " + n)
    }
}
```

Binding patterns cannot be combined with comma-separated alternatives in the
same arm.

### 41. Try / catch / finally

```amb
coba {
    omong("awal")
    ambyar("rusak saka program")
} tangkep e {
    omong("ketangkep: " + e)
} akhir {
    omong("akhir wis mlaku")
}
```

### 42. Throw and fatal error

```amb
ambyar("kesalahan sing bisa ditangkep")
mumet("kesalahan fatal")
```

### 43. Function declaration: `gawe`

```amb
gawe pinggih(n: angka): angka {
    balek n * 2
}

gawe salam(jeneng: teks): teks {
    balek "Halo, " + jeneng
}
```

Parameters may have defaults and the last may be variadic:

```amb
gawe tambah(a: angka, b: angka = 10): angka {
    balek a + b
}

gawe jumlah(...xs: angka): angka {
    muwani total = 0
    coli x ing xs { total += x }
    balek total
}
```

A default may use earlier parameters. A variadic parameter must be last and is
bound as an array.

### 44. Async function: `barengan gawe`

```amb
barengan gawe kerja(n: angka): angka {
    sabar(30)
    balek n * 2
}
muwani p = kerja(21)
omong("asil: " + enteni p)
```

### 45. Class declaration: `golongan`

```amb
golongan Kewan {
    umum muwani jeneng: teks = "?"
    umum saklek kaki: angka = 4
    pribadi muwani rahasia: teks = "diam"

    umum gawe anyar(j: teks) {
        iki.jeneng = j
    }

    umum gawe suara(): teks {
        balek iki.jeneng + " nggawe swara"
    }
}
```

Access modifiers are `umum`, `pribadi`, and `terlindungi`.

### 46. Inheritance

```amb
golongan Kucing warisan Kewan {
    umum muwani warna: teks = "ireng"

    umum gawe anyar(j: teks, w: teks) {
        turunan(j)
        iki.warna = w
    }

    umum gawe suara(): teks {
        balek iki.jeneng + " ngeong"
    }
}
```

`iki` is `this`; `turunan` is `super`.

### 47. Enum declaration: `pilihan`

```amb
pilihan Warna {
    Abang,
    Ijo,
    Biru
}
muwani w: Warna = Warna.Ijo
```

Variants are accessed as `Nama.Varian` and form a distinct static type.

### 48. Type alias: `tipe`

```amb
tipe Id = angka
tipe Nama = teks
```

### 49. Package declaration: `paket`

```amb
paket math
```

A module's package name is declared at the top of the file.

### 50. Export: `ekspor`

```amb
ekspor saklek jawaban = 42
ekspor gawe pinggih(n: angka): angka { balek n * 2 }
```

Without `ekspor`, a declaration is private to its module.

### 51. Import: `gawe` / `minangka` / legacy `impor`

```amb
gawe "pustaka/math.amb" minangka mt
omong(mt.jawaban)
omong(mt.pinggih(21))

impor "pustaka/math.amb" minangka mt   // ejaan lama, isih ditampa
```

Standard library imports resolve virtually even outside the repository:

```amb
gawe "std/json.amb" minangka json
gawe "std/math/basic.amb" minangka mt
```

### 52. Python import: `rodok`

```amb
rodok json minangka j
rodok numpy

muwani data = j.loads("{\"a\": 1}")
omong(data["a"])
```

Field access, calls, indexing, assignment, iteration, truth tests, and
printing are dispatched to Python for these values.

### 53. Header libraries (`.sirah`)

```amb
// pustaka/sapa.sirah
paket sapa
ekspor gawe salam(jeneng: teks): teks;
ekspor gawe cacah(n: angka): angka;
```

```amb
// pustaka/sapa.amb
gawe salam(jeneng: teks): teks {
    balek "Sugeng rawuh, ${jeneng}!"
}
gawe cacah(n: angka): angka {
    muwani total = 0
    coli i ing 1..=n { total += i }
    balek total
}
```

```amb
gawe "pustaka/sapa.sirah" minangka sapa
omong(sapa.salam("Amba"))
```

The loader pairs `foo.sirah` with `foo.amb`. Arity, annotated parameter types,
return type, and `barengan` must agree between declaration and implementation.

### 54. Raw-pointer block: `baku`

```amb
muwani x = 1
baku {
    muwani p = alamat x
    tulis(p, 2)
    omong(referensi p)
}
omong(x)
```

`baku` permits raw-pointer creation, dereference, write, and free. It does not
disable type checking or borrow checking.


### 55. Type annotation syntax

Annotations appear after `:` in bindings, parameters, return types, and class
fields:

```amb
muwani x: angka = 1
gawe f(a: teks, b: larik = []): logika { balek iyo }
golongan K { umum muwani n: angka = 0 }
```

A type is one of the built-in names (`angka`, `desimal`, `teks`, `logika`,
`larik`, `objek`, `kosong`, `janji`, `penunjuk`, `pinjaman`), a class name, an
enum name, or a type alias. Arrays use the bare `larik` type; there is no
generic annotation syntax such as `larik<teks>`. Unannotated parameters are the
gradual `Unknown` type.

### 56. Pattern grammar

```text
pola        := literal | "kosong" | jeneng | larik | objek | enum | pola "nek" ekspresi
larik       := "[" pola ("," pola)* "]"
objek       := "{" jeneng ":" pola ("," jeneng ":" pola)* "}"
enum        := Jeneng "." Varian
arm         := "nalika" pola ("," pola)* blok
default     := "nekora" blok
```

Examples:

```amb
cocok x {
    nalika [a, b] { omong(a + b) }
    nalika {jeneng: j} { omong(j) }
    nalika Warna.Ijo { omong("ijo") }
    nalika n nek n > 10 { omong("gedhe") }
    nalika n { omong("liya: " + n) }
    nekora { omong("ora cocog") }
}
```

A binding pattern may not be combined with comma-separated alternatives in the
same arm.

### 57. Module item grammar

```text
modul       := "paket" jeneng item*
item        := "ekspor" deklarasi | deklarasi | statement
deklarasi   := impor | fungsi | kelas | pilihan | tipe
impor       := ("gawe" | "impor") teks ("minangka" jeneng)?
             | "rodok" jeneng ("minangka" jeneng)?
fungsi      := "barengan"? "gawe" jeneng "(" param* ")" (":" tipe)? blok
             | "barengan"? "gawe" jeneng "(" param* ")" (":" tipe)? ";"
kelas       := "golongan" jeneng ("warisan" jeneng)? "{" anggota* "}"
pilihan     := "pilihan" jeneng "{" varian ("," varian)* ","? "}"
tipe        := "tipe" jeneng "=" tipe
param       := "..."? jeneng (":" tipe)? ("=" ekspresi)?
```

### 58. Statement grammar summary

Every statement may be followed by an optional `;`.

| Statement | Form |
| --- | --- |
| Expression | `ekspresi` |
| Block | `{ statement* }` |
| Mutable binding | `muwani jeneng (: tipe)? = ekspresi` |
| Immutable binding | `saklek jeneng (: tipe)? = ekspresi` |
| Short binding | `jeneng := ekspresi` |
| Assignment | `lvalue (= += -= *= /= %=) ekspresi` |
| Conditional | `nek ekspresi blok (lekora ekspresi blok)* (nekora blok)?` |
| While | `muter ekspresi blok` |
| Do-until | `nganti ekspresi blok` |
| For-each | `coli (jeneng ",")? jeneng ing ekspresi blok` |
| Label | `jeneng ":" statement loop` |
| Break/continue | `mandek` / `skip` (`ing` jeneng)? |
| Return | `balek ekspresi?` |
| Fire-and-forget | `gas ekspresi` |
| Exit | `wis ekspresi?` |
| Match | `cocok ekspresi "{" arm* default? "}"` |
| Try | `coba blok ("tangkep" jeneng blok)? ("akhir" blok)?` |
| Throw | `ambyar ekspresi` |
| Fatal | `mumet ekspresi` |
| Raw block | `baku blok` |

### 59. Expression grammar summary

Precedence is defined in section 18. Primary forms:

```text
ekspresi := assignment
primary  := angka | desimal | teks | "iyo" | "ora" | "kosong"
          | jeneng | "(" ekspresi ")"
          | "[" (ekspresi ("," ekspresi)*)? "]"
          | "{" (jeneng ":" ekspresi ("," ...)*)? "}"
          | "anyar" Jeneng "(" argumen* ")"
          | "opo"/"enteni"/"janji"/"alamat"/"referensi"/"pinjam" "muwani"? ekspresi
          | "-"/"+"/"!"/"~" ekspresi
          | ekspresi "(" argumen* ")"
          | ekspresi "." jeneng
          | ekspresi "[" ekspresi (".." ekspresi?)? "]"
```

An argument is positional or named:

```text
argumen := ekspresi | jeneng ":" ekspresi
```

### 60. Class member grammar

```text
anggota := akses? "muwani"/"saklek" jeneng (":" tipe)? ("=" ekspresi)?
         | akses? "barengan"? "gawe" "anyar" "(" param* ")" blok
         | akses? "barengan"? "gawe" jeneng "(" param* ")" (":" tipe)? blok
akses   := "umum" | "pribadi" | "terlindungi"
```

Inside methods, `iki` refers to the instance and `turunan(...)` calls the
parent constructor or method.

### 61. Module resolution rules

- A path is resolved relative to the importing file.
- A missing extension defaults to `.amb`.
- When both `foo.sirah` and `foo.amb` exist, importing `"foo"` prefers the
  header.
- Imports beginning with `std/` resolve against the embedded registry even
  when the working directory is elsewhere.
- Import cycles are rejected.
- Duplicate package names are rejected.
- `minangka` chooses a local alias; without it the module's package name is
  used.

### 62. Operator semantics

| Operator | Operands | Result |
| --- | --- | --- |
| `+` | number + number | numeric sum |
| `+` | text with anything | text concatenation |
| `+` | array + array | new concatenated array |
| `-` `*` `/` `%` `**` | numbers | numeric result; integer `/` truncates (`7 / 2 == 3`); division or modulo by zero raises a runtime error |
| `==` `!=` | any comparable values | equality; arrays/objects compare deeply |
| `<` `<=` `>` `>=` | numbers or text | ordered comparison |
| `&&` `\|\|` `!` | logical | boolean logic |
| `&` `\|` `^` `<<` `>>` `~` | integers | bitwise operations |
| `ing` | value, array/text/object | membership test |
| `..` `..=` | numbers | range materialized as an array value |
| `\|>` | value, function | inserts the value as the first argument |
| `as` | value, type | explicit cast |
| `=` `+=` `-=` `*=` `/=` `%=` | assignable target | assignment |

### 63. Ternary expression

```amb
nek kondisi { nilai_yen_bener } nekora { nilai_yen_salah }
```

```amb
muwani umur = 20
omong(nek umur >= 18 { "diwasa" } nekora { "bocah" })
omong(nek ora { 1 } nekora { 2 })
```

- Kondisi kudu `logika` (utawa `Unknown`).
- Cabang loro digabung: tipe padha, numerik digabung, utawa `Unknown`.
- Bisa disarang: `nek a { 1 } nekora { nek b { 2 } nekora { 3 } }`.
- Ing WGSL, cabang numerik dadi `select(nilai_salah, nilai_bener, kondisi)`.

### 64. Comprehensions

```amb
[elemen coli x ing iterable]
[elemen coli i, x ing iterable nek guard]
{kunci: nilai coli k, v ing iterable}
{kunci: nilai coli k, v ing iterable nek guard}
```

```amb
muwani xs = [1, 2, 3, 4]
omong([x * 2 coli x ing xs])            // [2, 4, 6, 8]
omong([x coli x ing xs nek x % 2 == 0])  // [2, 4]
omong([i + ":" + x coli i, x ing xs])    // ["0:1", "1:2", ...]

muwani o = {a: 1, b: 2}
omong({k: v * v coli k, v ing o})       // {a: 1, b: 4}
```

- `iterable` ngetutake aturan `coli`: larik, teks, objek, utawa range.
- Siji utawa loro jeneng binding (loro menehi indeks/kunci lan nilai).
- `guard` kudu `logika`.
- Ing komprehensi objek, ekspresi kunci sing ditulis sadurunge `:` dianggep jeneng variabel (utawa literal teks).
- Asil minangka larik/objek anyar; komprehensi dievaluasi sepisan.

### 65. With statement: `nganggo`

```amb
nganggo jeneng = ekspresi {
    blok
}
```

```amb
golongan Sumber {
    umum muwani jeneng: teks = ""
    umum gawe anyar(j: teks) { iki.jeneng = j }
    umum gawe mlebu() { omong("buka " + iki.jeneng) }
    umum gawe metu() { omong("tutup " + iki.jeneng) }
}
nganggo s = anyar Sumber("db") {
    omong("nganggo " + s.jeneng)
}
```

`nganggo` didesugar dadi binding immutable, `jeneng.mlebu()`, banjur
`coba { blok } akhir { jeneng.metu() }`. Kelas kasebut kudu duwe metode
`mlebu` lan `metu`. `metu` tetep mlaku nalika blok `balek`, `mandek`, utawa
`ambyar`.

### 66. Lambda expression

```amb
gawe (x: angka): angka {
    balek x * 2
}
```

A lambda is an expression: it can be stored, put in an array, passed as an
argument, returned, and called.

```amb
muwani pinggih = gawe (x: angka): angka { balek x * 2 }
omong(pinggih(21))

gawe "std/collections/array.amb" minangka a
omong(gabung(a.peta([1, 2, 3], gawe (x: angka): angka { balek x * x }), ","))
```

- Parameter and return annotations are optional; unannotated ones are
  `Unknown`.
- Default and variadic parameters are not supported in lambdas yet.
- Outer local variables are captured **by value** when the lambda is created.
  Reassigning the outer variable later does not change the captured copy, and
  assignments inside the lambda only change that copy.
- Arrays and objects are reference values: mutating a captured array/object
  is visible outside, because the captured value is the same heap pointer.
- A lambda cannot refer to itself through a captured binding (the binding does
  not exist yet at creation time).
- `iki` from an enclosing method is not available inside a lambda.

Lambda types print as `fungsi(param...) -> hasil`, and calling a non-function
value is an error.

### 67. Destructuring declaration

```amb
muwani [a, b] = [10, 20]
muwani {jeneng: j, umur: u} = {jeneng: "Amba", umur: 3}
muwani {x} = {x: 9}
```

- `[...]` njupuk elemen miturut indeks; sumber kudu larik utawa teks.
- `{kunci: jeneng}` njupuk field/kunci; `{kunci}` minangka singkatan.
- Sumber dievaluasi sepisan; saben target dadi variabel biasa.
- Bisa nganggo `muwani` utawa `saklek`, ing tingkat modul utawa ing njero fungsi.

### 68. Complete example

```amb
paket conto

gawe "std/json.amb" minangka json

pilihan Warna {
    Abang,
    Ijo
}

golongan Titik {
    umum muwani x: angka = 0
    umum muwani y: angka = 0

    umum gawe anyar(x: angka = 0, y: angka = 0) {
        iki.x = x
        iki.y = y
    }

    umum gawe teks(): teks {
        balek "(${iki.x}, ${iki.y})"
    }
}

barengan gawe jumlah(a: angka, b: angka): angka {
    sabar(1)
    balek a + b
}

muwani t = anyar Titik(2, 3)
muwani w: Warna = Warna.Ijo
cocok w {
    nalika Warna.Abang { omong("abang") }
    nalika Warna.Ijo { omong("ijo: " + t.teks()) }
}
omong(json.stringify({titik: t.teks(), jumlah: enteni jumlah(2, 3)}))
```

## Type System

Ambalang checks types statically, with inference and one deliberate gradual
escape hatch.

### Built-in type names

| Type | Meaning |
| --- | --- |
| `angka` | Integer |
| `desimal` | Floating point |
| `teks` | Text |
| `logika` | Boolean |
| `larik` | Array |
| `objek` | Object/map |
| `kosong` | Null/unit |
| `janji` | Promise |
| `penunjuk` | Raw pointer |
| `pinjaman` | Borrowed reference |

### Inference

- Local variables infer from the initializer.
- Once inferred, a type is fixed; assigning text to an `angka` is an error.
- Array literals join element types; an empty array starts as
  `larik<Unknown>`.
- Function return types are collected from `balek` expressions when not
  annotated.
- Unannotated parameters are `Unknown`, compatible with every type.

### Compatibility

- `Unknown` is compatible with all types.
- `kosong` is distinct from `angka`, `teks`, and class types.
- A subclass instance is compatible with its ancestor type.
- Arrays and promises compare element types.
- A mutable borrow can be used where a shared borrow is expected; the reverse
  is rejected.

### What the checker validates

Initializers and assignments, function/method arity and argument types,
constructor arguments, return values, field/method lookup through inheritance,
array indexing/slicing/iteration, membership tests, built-in argument types,
casts and `opo`, match pattern compatibility, boolean conditions, and
promise/await types.

## Memory and Borrowing

### Managed values

Strings, arrays, objects, and class instances are runtime values that stay
alive for the process lifetime (arena-style). They do not require manual
`free`.

### Checked references

A borrow points at a variable, field, or array element. The borrow checker
enforces:

- shared borrows (`pinjam`) allow multiple readers but no writes;
- mutable borrows (`pinjam muwani`) are exclusive;
- an owner cannot be written while borrowed;
- an owner cannot be read directly while mutably borrowed;
- a borrow cannot outlive the storage it points to;
- references cannot escape a function, be stored in arrays/objects/fields, or
  be copied into unrelated bindings;
- re-borrowing a reference is rejected.

Temporary borrows end at the end of the statement. Borrows stored in a local
reference live until that reference's scope ends.

## Built-in Functions

Built-ins are ordinary names, not reserved words. User declarations shadow
them.

### Core and I/O

| Built-in | Description |
| --- | --- |
| `omong(...)` | Print values to stdout with a newline. |
| `raimu(...)` | Print values to stderr with a newline. |
| `takon([prompt])` | Read a line of input; returns text. |
| `dawa(x)` | Length of text, array, object, or instance. |
| `dorong(array, value)` | Append to an array; returns the array. |
| `buang(array)` | Remove and return the last array element. |
| `kunci(object)` | Return an array of object keys. |
| `sabar(ms)` | Sleep for the given milliseconds. |
| `alokasi(n)` | Allocate `n` raw bytes; requires `baku`. |
| `bebas(pointer)` | Free raw memory; requires `baku`. |
| `tulis(pointer, value)` | Write through a mutable borrow or raw pointer. |

### Text

| Built-in | Description |
| --- | --- |
| `gedhe(text)` | Uppercase ASCII text. |
| `cilik(text)` | Lowercase ASCII text. |
| `trim(text)` | Remove leading/trailing whitespace. |
| `pecah(text, separator)` | Split text into an array. |
| `gabung(array, separator)` | Join array values into text. |
| `ganti(text, from, to)` | Replace every occurrence. |
| `golek(text, part)` | Byte index of `part`, or `-1`. |
| `wiwiti(text, prefix)` | Whether text starts with prefix. |
| `pungkasan(text, suffix)` | Whether text ends with suffix. |
| `angka_dari(text)` | Parse text as an integer. |
| `desimal_dari(text)` | Parse text as a decimal. |
| `kode_karakter(text)` | First byte/code unit of a one-character text. |
| `karakter_dari(code)` | UTF-8 text for a Unicode code point. |
| `byte_dari(n)` | One-byte text for `n` in 0..255. |

### Numeric

`akar`, `mutlak`, `lantai`, `langit`, `bulat`, `min`, `maks`, `sin`, `cos`,
`tan`, `atan2`, `log`, `exp`.

### Collections

`urut`, `balik`, `indeks`, `ana_kunci`, `jupuk`, `buang_kunci`.

### Files, environment, process

`waca_berkas`, `tulis_berkas`, `ana_berkas`, `busak_berkas`, `argumen`, `env`,
`set_env`, `direktori_kerja`, `ganti_direktori`, `jalankan`,
`jalankan_output`.

### Time and randomness

`wektu`, `wektu_mili`, `acak`, `acak_rentang`.

### Python bridge

`py_impor`, `py_panggil`, `py_ambil`, `py_ana`, `py_jenis`, `py_panggil_kw`,
`py_set`, `py_nilai`, `py_teks`, `py_eval`, `py_eksekusi`, `py_lepas`,
`py_ukur`, `py_repr`, `py_dir`.

Python callables are first-class: `muwani akar = m.sqrt` then `akar(81)` works.
Python tuples returned to Ambalang are converted to arrays.

If `libpython` is not present, calling a `py_*` built-in raises a normal
Ambalang error that `coba`/`tangkep` can catch. Set `AMBALANG_PYTHON_LIB` to an
explicit shared-library path when automatic discovery fails. The bridge is
intended for single-threaded use.

## Standard Library

The standard library is written in Ambalang and embedded into the compiler, so
`std/...` imports work from any working directory. The full, always-current
index is [`std/KATALOG.md`](std/KATALOG.md), generated by
`tools/stdlib-index.sh`.

| Area | Modules | Examples |
| --- | --- | --- |
| Core | 4 | `core/types`, `core/conversion`, `core/option`, `core/result` |
| Collections | 16 | `array`, `map`, `set`, `stack`, `queue`, `heap`, `lru`, `graph`, `bitset`, `trie`, `disjoint_set`, `ring`, `deque`, `bst`, `bloom`, `ordered_map` |
| Math | 13 | `basic`, `random`, `vector`, `matrix`, `matrix_ext`, `geometry`, `stats`, `fraction`, `complex`, `number_theory`, `interpolasi`, `bigint`, `kombinatorik` |
| Algorithms | 9 | `urut`, `golek`, `dinamis`, `kompresi`, `regex_lite`, `sudoku`, `dijkstra`, `backtracking`, `bit` |
| Encoding | 5 | `base32`, `varint`, `hex`, `base58`, `utf8` |
| Crypto | 2 | `caesar`, `sha256` |
| Data formats | 3 | `ini`, `xml`, `yaml_lite` |
| Networking | 4 | `ip`, `url`, `html`, `http` |
| Text | 6 | `template`, `slug`, `markdown`, `wrap`, `format`, `roman` |
| I/O | 5 | `console`, `file`, `path`, `buffer`, `tempfile` |
| System | 3 | `environment`, `platform`, `terminal` |
| Testing | 1 | `bench` |
| Root modules | 13 | `json`, `csv`, `base64`, `datetime`, `uuid`, `hash`, `sort`, `log`, `test`, `iter`, `otomatisasi`, `validasi`, `text` |

Import a module and choose a short alias:

```amb
gawe "std/json.amb" minangka json
gawe "std/math/basic.amb" minangka mt

omong(json.stringify({skor: mt.gcd(12, 18)}))
omong(json.parse("{\"a\":1}").a)
```

Modules declare unique package names such as `std_json`, so importers should
choose their own alias with `minangka`.

## Architecture

```mermaid
flowchart LR
    A[".amb source"] --> B["Lexer<br/>lexer.rs"]
    B --> C["Parser<br/>parser.rs"]
    C --> D["AST<br/>ast.rs"]
    D --> E["Module loader<br/>program.rs"]
    E --> F["Type checker<br/>types.rs"]
    F --> G["Borrow checker<br/>borrow.rs"]
    G --> H["C backend<br/>codegen.rs"]
    G --> I["WGSL backend<br/>wgsl.rs"]
    H --> J["cc + embedded runtime"]
    J --> K["Native executable"]
    I --> L[".wgsl"]
```

### Declarative syntax branches

Vocabulary and feature metadata live outside the compiler core in
`sintaks/<kategori>/<fitur>.toml` - one folder branch per construct. Each
branch records the canonical name, category, kind, status (`implemented`,
`proposed`, `duplikat`, or `rejected`), a short function, and an example.
`tests/tooling.rs` enforces unique names, matching categories, valid statuses,
and that implemented keywords/built-ins exist in `src/lang.rs`.

The parser and code generator remain in Rust: the branches are an
authoritative catalog and vocabulary source, not dynamically loaded parser
plugins. A fully plugin-based grammar would require a stable syntax-plugin
interface and is tracked as roadmap work.

### Front end

- `src/lexer.rs` tokenizes identifiers, numbers, strings, comments, and
  operators. Hyphenated words are never fused.
- `src/parser.rs` is a recursive-descent parser with explicit precedence and a
  nesting limit.
- `src/ast.rs` defines spans, statements, expressions, patterns, and items.
- `src/program.rs` loads imports, canonicalizes paths, detects cycles, builds
  symbol tables, resolves aliases/classes, and orders modules.
- `src/types.rs` performs type checking and inference.
- `src/borrow.rs` checks reference aliasing and lifetimes.
- `src/lang.rs` owns the keyword and built-in vocabulary.
- `src/pustaka.rs` resolves the embedded standard library.
- `src/error.rs` formats diagnostics with source snippets.

### C backend

- `src/codegen.rs` lowers the checked AST to C.
- The runtime is embedded as an amalgamation generated by `build.rs`.
- Generated code is compiled with `cc -std=gnu11 -O2 -pthread ... -lm`.
- `emit-c` output is standalone: it contains the runtime and needs no
  Ambalang-specific headers.

### WGSL backend

- `src/wgsl.rs` lowers a restricted numeric subset to WGSL.
- Unsupported constructs produce explicit diagnostics.

## Runtime Architecture

```text
runtime/include/ambalang/
  runtime.h    umbrella header
  platform.h   OS/CRT portability shims
  value.h      AmbaValue, AmbaKind
  string.h     AmbaString
  array.h      AmbaArray, AmbaMap, AmbaMapEntry
  memory.h     AmbaPointer
  async.h      AmbaPromise
  object.h     classes, instances, metadata
  error.h      AmbaTryState
```

```text
runtime/src/
  platform.c   portability helpers (UTF-8/wide paths, clock, sleep, sizes)
  value.c      value constructors
  error.c      exceptions and try/catch
  string.c     strings, buffers, formatting, printing
  array.c      arrays, maps, hash index
  convert.c    conversions and runtime type checks
  operator.c   arithmetic, comparison, equality, membership
  io.c         print/input helpers
  pointer.c    raw pointers and borrow mutability
  async.c      promises and pthread-backed async
  object.c     classes, instances, fields, methods
  numeric.c    numeric built-ins
  text.c       text built-ins
  collection.c collection built-ins
  file.c       file I/O built-ins
  env.c        arguments, environment, working directory
  system.c     time, randomness, process helpers
  python.c     optional CPython bridge
```

`build.rs` expands local headers, concatenates the C modules in dependency
order into `$OUT_DIR/runtime_amalgam.c`, and also generates the std module
registry from `std/`.

## WGSL Backend

`emit-wgsl` supports a deliberately small numeric subset.

### Supported

- Top-level, non-async functions.
- Annotated parameters and return type of `angka` or `desimal`.
- At least one parameter, a return on every path.
- Integer/float literals and booleans.
- Local variables with initializers.
- `nek`, `muter`, `coli` over integer ranges, `mandek`, `skip`, `balek`.
- Assignments and compound assignments.
- Arithmetic, comparison, logical, and bitwise operators.
- Numeric built-ins: `akar`, `mutlak`, `lantai`, `langit`, `bulat`, `min`,
  `maks`, `sin`, `cos`, `tan`, `log`, `exp`.
- Direct calls to other supported functions.
- Casts to `angka` and `desimal`.

### Rejected

Recursion, text, arrays, objects, classes, methods, promises, pointers,
borrows, `cocok`, labeled loops, default/variadic parameters, `ing`
membership, async functions, unannotated numeric signatures, and dynamic
field/index access.

Each selected function becomes a `@compute @workgroup_size(1)` entry point.
The generated WGSL is portable compute output; a GPU runtime, pipeline
builder, and shader validator are not part of this repository yet.

## Cross-Platform Engineering

- `platform.h`/`platform.c` isolate Windows, macOS, and Linux differences.
- Windows path and command strings are converted from UTF-8 to UTF-16 and sent
  through wide CRT functions.
- The C compiler and linker flags are chosen per platform (`-pthread` and
  `-ldl` only where they exist, `-lm` everywhere it is needed).
- Executables get the `.exe` suffix on Windows.
- `CC` can point at a wrapper (used for ASan/UBSan/TSan audits).
- Binaries for Windows and macOS can be cross-compiled from Linux; the
  release workflow also builds natively on each OS.

## Performance

`bench/run.sh` runs small self-timing programs. Representative results on the
development machine:

```text
array.amb    array=5000:25031078 1ms
fib.amb      fib(24)=46368 1ms
loop.amb     loop=124999750000 6ms
string.amb   string dawa=5000 biasa=7ms buffer=1ms
```

Two measured improvements landed in 0.1.27:

| Change | Before | After |
| --- | --- | --- |
| Object lookup (200k lookups, 5k keys) | 1214 ms | 47 ms |
| String building 5000 pieces | 7 ms naive | 1 ms with `std/io/buffer` |

The object map keeps insertion order for iteration while using an FNV-1a hash
index for lookup. The standard-library registry uses binary search.

## Quality and Testing

```sh
cargo test --release          # 105 tests
tools/stdlib-check.sh        # every embedded std module
bench/run.sh                 # runtime benchmarks
packaging/build-all.sh       # all installers
```

The suite covers unit tests for the lexer/language vocabulary, end-to-end
language semantics, type and borrow errors, raw-pointer gating, built-in
shadowing, WGSL generation and its golden file, the standard library, the CLI,
REPL, test runner, installers, and cross-platform runtime compilation when the
corresponding toolchains are available.

Robustness audits in 0.1.27:

- random malformed sources never panic the compiler;
- invalid UTF-8 is rejected cleanly;
- deeply nested expressions and blocks hit a clean 512-level limit; expression
  chains, assignments, patterns, unary operators, interpolation, arrays,
  objects, and calls are bounded the same way; malformed random inputs never
  panic or overflow the stack;
- ASan + UBSan report no memory errors or undefined behavior on every example;
- TSan reports no data races on concurrent async allocation and RNG stress.

Ambalang programs can use the same runner convention. Name a file
`*_test.amb` and make it exit nonzero on failure:

```amb
gawe "std/test.amb" minangka t
t.padha(2 + 2, 4, "penjumlahan")
t.bener(3 > 2, "perbandingan")
t.ringkesan()
```

```sh
ambalang test
ambalang test tests/
```

## Project Layout

```text
ambalang/
├── Cargo.toml
├── Cargo.lock
├── build.rs                 # runtime amalgamation + std registry generation
├── install.sh
├── uninstall.sh
├── bench/                   # benchmark programs and runner
├── tools/
│   ├── stdlib-index.sh      # regenerate std/KATALOG.md
│   └── stdlib-check.sh      # import/check every std module
├── sintaks/                 # cabang TOML: folder per kategori lan fitur
├── packaging/
│   ├── version.sh           # version from Cargo.toml
│   ├── build-all.sh         # every package the host can build
│   ├── linux/               # deb, rpm, tar.gz, AppImage, PKGBUILD, APKBUILD
│   ├── windows/             # NSIS, Inno Setup, WiX/wixl
│   └── macos/               # dmg, pkg, Homebrew, udif.py, install.command
├── public/
│   ├── logo.png
│   └── meme1.jpeg ... meme4.jpeg
├── src/
│   ├── main.rs  cli.rs  lang.rs  lexer.rs  parser.rs  ast.rs
│   ├── program.rs  types.rs  borrow.rs  codegen.rs  wgsl.rs
│   ├── pustaka.rs  error.rs
├── std/                     # 84 embedded modules + KATALOG.md
├── runtime/
│   ├── include/ambalang/*.h
│   └── src/*.c
├── examples/                # language examples 01..18
├── conto/                   # newest-syntax examples, including scraping
├── shaders/                 # WGSL samples
├── grammars/ambalang/       # TextMate grammar
├── contrib/linguist/        # GitHub Linguist submission
└── tests/
    ├── language.rs
    ├── tooling.rs
    ├── stdlib_luas.rs
    └── robustness.rs
```

## Examples

| File | Demonstrates |
| --- | --- |
| `examples/01_halo.amb` | Printing text. |
| `examples/02_dasar.amb` | Variables, arithmetic, arrays, functions, objects. |
| `examples/03_kontrol.amb` | Conditionals, loops, break/continue, boolean logic. |
| `examples/04_kesalahan.amb` | Try/catch/finally and returns through finally. |
| `examples/05_oop.amb` | Classes, inheritance, constructors, access modifiers. |
| `examples/06_modul.amb` | Imports, exports, aliases, cross-module calls. |
| `examples/07_async.amb` | Async functions, promises, await, type-of. |
| `examples/08_cocok.amb` | Pattern matching. |
| `examples/09_memori.amb` | Shared/mutable borrows and a `baku` block. |
| `examples/10_tipe.amb` | Type aliases, casts, checked casts, type-of. |
| `examples/11_iterasi.amb` | For-each over arrays, objects, ranges, slices. |
| `examples/12_wgsl.amb` | Numeric functions suitable for WGSL generation. |
| `examples/13_pustaka.amb` | Text, math, collection, time, random built-ins. |
| `examples/14_std.amb` | The embedded standard library end to end. |
| `examples/15_pilihan.amb` | Nominal enums and matching. |
| `examples/16_gaya.amb` | `:=`, interpolation, Python-style iteration, tables. |
| `examples/17_python.amb` | The optional Python bridge. |
| `examples/18_pustaka_luwih.amb` | Geometry, statistics, heap, LRU, hex, URL, validation, template. |
| `examples/19_fitur_anyar.amb` | Ternary, list comprehensions, and `nganggo` (with). |
| `conto/05_scraping.amb` | HTML scraping from a URL or local file, JSON output, `std/net/html.amb`. |

Run all examples:

```sh
for f in examples/*.amb conto/*.amb; do
    ./target/release/ambalang run "$f"
done
```

## Language Tooling

- **TextMate grammar:** `grammars/ambalang/syntaxes/ambalang.tmLanguage.json`,
  scope `source.ambalang`, MIT. It colors declarations, classes, enums,
  aliases, namespaces, labels, enum variants, method and function calls,
  comments, both string styles with `${...}` interpolation and every escape,
  decimal/hex/binary/float numbers, booleans, null, every keyword group, every
  built-in function group, primitive types, operators, and bracket punctuation.
- **VS Code extension manifest:** `grammars/ambalang/package.json` registers
  `.amb` and `.sirah`, the grammar, `language-configuration.json` (comments,
  brackets, auto-closing/surrounding pairs, indentation rules), smart
  completion, hover, signature help, document outline, folding, quick fixes,
  formatting, compiler-backed diagnostics, and a DAP debugger for the
  instrumented `--debug` runtime.
- **Try it:** open `grammars/ambalang` in VS Code and press `F5` to launch the
  extension host, then open any `.amb` file. Other editors can load the
  TextMate grammar directly.
- **Linguist submission package:** `contrib/linguist` with a ready-to-paste
  `languages.yml` entry, MIT-licensed samples, and upstream PR steps.
- **Proposed GitHub color:** `#0B6E8A` (sea blue).

GitHub displays a custom language only after
[`github-linguist/linguist`](https://github.com/github-linguist/linguist)
accepts it.

## Design Tradeoffs

- **Static front end, dynamic runtime representation.** `AmbaValue` keeps the
  runtime simple; annotated boundaries still receive runtime checks.
- **Gradual `Unknown` for unannotated parameters.** This avoids whole-program
  inference while keeping local inference precise.
- **Process-lifetime heap values.** This trades deterministic destruction for
  simplicity. Raw allocation remains available in `baku`.
- **Reference-level borrowing, not full move semantics.**
- **A narrow WGSL subset.** Correct output for what it supports, explicit
  rejection for the rest.
- **No external Rust crates.** The compiler and runtime stay self-contained.

## Limitations

- Unannotated function parameters are gradual, not fully inferred across all
  call sites.
- No generics, traits, interfaces, or operator overloading.
- Closure capture is by value only; there are no shared mutable capture cells,
  and a lambda cannot capture `iki` or recurse through its own binding.
- Enum variants are integers at runtime; use `cocok` to render a readable name.
- No move semantics; heap values live for the process.
- No GPU runtime, pipeline builder, or shader validator.
- No bytecode VM, LLVM backend, or native IR optimizer.
- The standard library has 84 modules and is still growing; there is no package
  manager, language server, or formatter.
- The Python bridge requires a CPython shared library, is single-threaded, and
  uses manual handles; call `py_lepas` for long-lived objects.
- macOS `.pkg` must be built on macOS. Windows ARM64 and Linux armv7 are built
  by the CI matrix when those toolchains are present.

## Roadmap

| Horizon | Work |
| --- | --- |
| Now | Keep the C/WGSL backends correct; grow tests, benchmarks, and examples. |
| Next | Grow the standard library toward a broad, documented catalog. |
| Next | Expand WGSL to arrays, structs, workgroup memory, and validation. |
| Next | Add an intermediate representation, verifier, and optimization passes. |
| Next | Shared mutable capture cells and lambda self-reference. |
| Later | Package management, formatting, LSP, and debugging. |
| Later | Deeper ownership analysis and additional native backends. |

## Meme Gallery

Original Ambalang meme cards, stored as-is in `public/`:

| | |
| --- | --- |
| ![Meme 1](public/meme1.jpeg) | ![Meme 2](public/meme2.jpeg) |
| ![Meme 3](public/meme3.jpeg) | ![Meme 4](public/meme4.jpeg) |

## Security

Ambalang runs with the privileges of the user: treat an `.amb` file like a
shell script. Report vulnerabilities privately following
[`SECURITY.md`](SECURITY.md) - not in a public issue. Prebuilt installers are
currently unsigned; verify checksums or build from source.

## Contributing

Contributions are welcome. See [`CONTRIBUTING.md`](CONTRIBUTING.md) for the
full guide. Keep the suite green:

```sh
cargo test --release
tools/stdlib-check.sh
for f in examples/*.amb conto/*.amb; do ./target/release/ambalang run "$f"; done
```

Prefer real, tested modules over empty scaffolding. If you change the WGSL
backend intentionally, regenerate the golden file and include it in the change.
If you add or remove a std module, run `tools/stdlib-index.sh` so
`std/KATALOG.md` stays current.

## License

MIT. See `Cargo.toml` for the license declaration.
