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
  <a href="#language-tour">Language</a> ·
  <a href="#type-system">Types</a> ·
  <a href="#memory-and-borrowing">Memory</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#wgsl-backend">WGSL</a> ·
  <a href="#roadmap">Roadmap</a>
</p>

---

> **Status:** early-stage compiler and runtime. Ambalang is suitable for
> language experiments, compiler research, and small programs. It is not yet
> production-ready.

## Why Ambalang?

Ambalang explores a simple question: can a language feel culturally distinct
without sacrificing the properties programmers expect from a serious tool?

Its answer is a small, statically checked language with:

- a **minimal reserved vocabulary** and user-shadowable built-ins;
- an **unambiguous grammar** with no hyphen-fused keywords;
- **local type inference** instead of mandatory annotations;
- **borrow-checked references** and explicit opt-in for raw pointers;
- a **self-contained C backend** and a **numeric WGSL backend**;
- a runtime and compiler that are easy to read, test, and extend.

The name and vocabulary are inspired by Javanese. The implementation does not
depend on C for its syntax: Ambalang has its own lexer, parser, AST, precedence
rules, module loader, type checker, and borrow checker.

## At a Glance

| Property | Value |
| --- | --- |
| Compiler | Rust (edition 2021) |
| Runtime | C11 with pthreads and libm |
| Native backend | C, compiled with `cc` |
| GPU backend | WGSL for a numeric compute subset |
| Typing | Static checking with inference and gradual `Unknown` |
| Memory model | Arena-managed heap values, borrow-checked references, raw pointers only in `baku` |
| Module system | Packages, imports, aliases, exports, cycle detection |
| Standard library | 61 embedded Ambalang modules under `std/` |
| Python interop | Optional `py_*` bridge to the real CPython runtime and its ecosystem |
| Object model | Classes, inheritance, constructors, access modifiers, nominal enums |
| Declarations | Functions with default and variadic parameters, classes, enums, type aliases, `:=` short declarations |
| Ergonomics | `${...}` text interpolation, REPL, project scaffold, test runner, AST dump, debug builds |
| Control flow | `nek`/`lekora`/`nekora`, `muter`, `nganti`, `coli`, `cocok` with guards, labeled loops |
| Error handling | `coba` / `tangkep` / `akhir`, plus `ambyar` and `mumet` |
| Concurrency | Promise values backed by pthreads |
| License | MIT, as declared in `Cargo.toml` |

## Design Principles

### 1. Reserve only what the grammar needs

Keywords are syntax, not a list of every useful word. Built-in functions such
as `omong`, `dawa`, and `dorong`, and primitive type names such as `angka` and
`teks`, remain valid variable names. Resolution prefers user symbols, so a user
function named `dawa` shadows the built-in.

`src/lang.rs` is the single source of truth for this vocabulary.

### 2. Make ambiguity impossible

`lekora` and `nekora` are single identifiers for `else if` and `else`. The
lexer never fuses `lek-ora` into a keyword, and `-` is always subtraction.

### 3. Infer locally, check globally

`muwani umur = 20` is inferred as `angka`. Annotations are optional, but every
annotation that exists is enforced. Unannotated parameters are gradual
(`Unknown`) rather than silently dynamic everywhere.

### 4. Borrow before reaching for pointers

Safe references use `pinjam` and `pinjam muwani`. Raw pointers, raw memory, and
manual frees require an explicit `baku` block. Heap values are managed by the
runtime; references are checked for aliasing, mutation, and lifetime conflicts.

### 5. Own the grammar

The C backend is a target, not a parser. Ambalang defines its own tokens,
precedence, statements, declarations, and diagnostics. The same front end drives
both the C and WGSL backends.

## Requirements

- **Rust:** stable toolchain with edition 2021 support. Tested with Rust 1.85.
- **C compiler:** GCC or Clang with GNU C11 support: `cc` on Linux and macOS,
  MinGW-w64 `gcc` or `clang` on Windows.
- **System libraries:** pthreads, libm, and libdl on Linux. macOS provides
  pthreads and libm through libSystem; Windows uses winpthreads from MinGW-w64.
- **Python (optional):** a CPython 3 shared library (`libpython3.x.so`,
  `libpython3.x.dylib`, or `python3xx.dll`) enables the `py_*` bridge. The
  interpreter and its packages are only loaded when a program uses those
  built-ins.
- **Platform:** Linux (x86_64, aarch64, i686, armv7), macOS (arm64, x86_64),
  and Windows (x86_64, i686, aarch64 through MinGW-w64).

On Debian or Ubuntu:

```sh
sudo apt install build-essential
# optional, for the Python bridge:
sudo apt install python3
```

On macOS, install the Command Line Tools:

```sh
xcode-select --install
```

On Windows, install Rust from <https://rustup.rs> and MinGW-w64 (for example
through MSYS2 or `winget install MartinStorsjo.LLVM-MinGW`), then make sure
`gcc` or `clang` is on `PATH`.

No external Rust crates are required.

## Installation

Clone the repository and run the installer:

```sh
git clone <repository-url> ambalang
cd ambalang
./install.sh
```

`install.sh` builds the release binary and installs it as `/usr/bin/ambalang`.
If the directory is not writable, the script uses `sudo` automatically. To
install for the current user without root instead:

```sh
./install.sh --user             # ~/.local/bin
```

Or choose the destination explicitly:

```sh
./install.sh --bin-dir "$HOME/bin"
```

Remove it later with the matching uninstaller:

```sh
./uninstall.sh                  # from /usr/bin
./uninstall.sh --user           # from ~/.local/bin
./uninstall.sh --bin-dir "$HOME/bin"
```

Verify:

```sh
ambalang version
ambalang help
```

Building by hand remains supported:

```sh
cargo build --release
# target/release/ambalang
```

or, to let Cargo manage the binary directory:

```sh
cargo install --path .
```

### Native Installers

Prebuilt packages are produced by `.github/workflows/release.yml` for every
supported platform. All artifacts land in `dist/` and use the version from
`Cargo.toml` (currently 0.1.27).

| OS | Format | Build command |
| --- | --- | --- |
| Linux | `.deb` | `packaging/linux/build-deb.sh amd64` |
| Linux | `.rpm` | `packaging/linux/build-rpm.sh` |
| Linux | `.tar.gz` | `packaging/linux/build-tarball.sh linux x86_64` |
| Linux (Arch) | `PKGBUILD` | `cd packaging/linux && makepkg -si` |
| Linux (Alpine) | `APKBUILD` | `abuild -r` |
| Linux (semua) | `.AppImage` | `packaging/linux/build-appimage.sh x86_64` |
| Windows | `.exe` (Inno Setup) | `packaging/windows/build.ps1 -Arch x86_64` |
| Windows | `.exe` (NSIS, bisa saka Linux) | `packaging/windows/build-nsis.sh x86_64` |
| Windows | `.msi` (WiX) | `packaging/windows/build.ps1 -Arch x86_64` |
| Windows | `.msi` (wixl, saka Linux) | `packaging/windows/build-wixl.sh x86_64` |
| macOS | `.dmg` (uga saka Linux) | `packaging/macos/build-dmg.sh arm64` |
| macOS | `.pkg` | `packaging/macos/build-pkg.sh arm64` |
| macOS | Homebrew | `brew install --build-from-source packaging/macos/ambalang.rb` |

Supported architectures:

- **Linux:** x86_64, aarch64, i686, armv7 (`.deb`, `.rpm`, `.tar.gz`).
- **Windows:** x86_64, i686, aarch64 (`.exe`, `.msi`).
- **macOS:** arm64 and x86_64 (`.dmg`, `.pkg`); Apple no longer supports 32-bit.

Install a Debian package:

```sh
sudo dpkg -i dist/ambalang_0.1.27-1_amd64.deb
```

Install an RPM:

```sh
sudo rpm -i dist/ambalang-0.1.27-1.x86_64.rpm
```

Built artifacts for 0.1.27 include `.deb` (amd64, arm64, i386), `.rpm`
(x86_64, aarch64, i686), `.tar.gz`, `.AppImage` (x86_64), Windows
`.exe`/`.msi` (x86_64 and i686), and macOS `.dmg` (arm64 and x86_64), all
verified. `.pkg` still requires macOS,
because `pkgbuild` and the Apple SDK are macOS-only; the script and the release
workflow are ready for that step. `.dmg` itself can be built on Linux: the
script uses `hdiutil` when available, otherwise an HFS+ image (as root) or an
ISO/HFS hybrid, wrapped in a UDIF trailer by `packaging/macos/udif.py`.

After building the target binaries, `packaging/build-all.sh` regenerates every
supported package from `dist/` in one step. See `packaging/README.md` for
prerequisites and notes on code signing, Windows C compiler requirements, and
cross-architecture builds.

## Quick Start

Create `hello.amb`:

```amb
omong("Halo, ambalang!");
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
ambalang emit-c <berkas.amb> [-o <output>]
ambalang emit-wgsl <berkas.amb> [--fungsi <nama>] [-o <output>]
ambalang emit-ast <berkas.amb>
ambalang repl
ambalang new <direktori>
ambalang test [berkas-utawa-direktori...]
ambalang doctor
ambalang version
ambalang help
```

| Command | Purpose |
| --- | --- |
| `run` | Compiles to a temporary executable and runs it. Arguments after `--` are forwarded to the program. |
| `build` | Produces an executable. Without `-o`, the output is placed beside the source using the source stem. |
| `check` | Runs the full front end, then checks the generated C with the C compiler. |
| `emit-c` | Writes the self-contained C program to stdout or a file. |
| `emit-wgsl` | Emits WGSL for the supported numeric subset. `--fungsi` selects one entry point. |
| `emit-ast` | Dumps the parsed AST of the main module for compiler debugging. |
| `repl` | Starts an interactive session; declarations persist, expressions print their value. |
| `new` | Scaffolds a runnable project directory with `main.amb`. |
| `test` | Runs every `*_test.amb` file under the given paths (or the working directory). A test passes when its program exits 0. |
| `doctor` | Reports the platform, C compiler, embedded std modules, and executable path. |
| `version` | Prints the compiler version. |
| `help` | Prints command help. |

`--debug` (or `-g`) compiles with `-O0 -g -fno-omit-frame-pointer` instead of
`-O2`, so the resulting binary can be inspected with `gdb` or `lldb`:

```sh
ambalang build --debug hello.amb -o hello-debug
gdb ./hello-debug
```

The REPL understands `:help`, `:reset`, and `:metu` (or `:quit`). Piped input
works too:

```sh
printf 'x := 2\nx * 3\n:quit\n' | ambalang repl
```

The CLI colors help, diagnostics, and progress only when the output stream is a
terminal. Piped output stays plain, and `NO_COLOR=1` disables color explicitly.
Compilation progress goes to stderr, so program output and emitted code on
stdout remain clean for scripts:

```sh
ambalang emit-c hello.amb > hello.c
```

The C backend honors `CC`:

```sh
CC=clang ambalang build hello.amb
```

## Language Tour

### Lexical Foundations

```amb
// line comment
# also a line comment
/* block comment */
```

Statements are separated by optional semicolons - they can be omitted
entirely. Blocks use braces. The only place a semicolon is significant is a
body-less declaration in a `.sirah` header (`gawe f(...): tipe;`).

### Bindings and Types

```amb
muwani umur = 20;           // mutable, inferred as angka
saklek jeneng = "Amba";     // immutable
muwani skor: desimal = 3.5; // explicit annotation
umur_lair := 2003;          // short declaration: mutable and inferred
```

- `muwani` declares a mutable binding.
- `saklek` declares an immutable binding and requires an initializer.
- `:=` is the short form of `muwani <name> = <expr>`.
- Type annotations follow `:`.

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

```amb
muwani a = 42;
muwani b = 3.14;
muwani c = "teks";
muwani d = iyo;
muwani e = ora;
muwani f = kosong;
```

### Operators

```text
+  -  *  /  %  **
== != <  <= >  >=
&& ||
&  |  ^  << >>
!  ~
=  += -= *= /= %=
.. ..=
|>
```

- `..` is an exclusive range; `..=` is inclusive.
- `|>` pipes a value into a call.
- `ing` tests membership: `2 ing xs`, `"mul" ing "ambalang"`.

### Text Interpolation

Text literals can embed expressions with `${...}`:

```amb
muwani jeneng = "Amba";
muwani skor = 7;
omong("Halo, ${jeneng}! Skor: ${skor + 1}");
```

- Both quote styles interpolate.
- The embedded expression may contain calls, nested braces, and strings.
- `\$` writes a literal dollar sign: `"\${jeneng}"` prints `${jeneng}`.
- An empty `${}` is a compile error.

Interpolation is ordinary text concatenation after parsing, so it works
everywhere text is accepted.

### Functions

```amb
gawe pinggih(n: angka): angka {
    balek n * 2;
}

gawe salam(jeneng: teks): teks {
    balek "Halo, " + jeneng;
}
```

Calls accept named arguments, which are matched to parameter names:

```amb
gawe pesen(isi: teks, tingkat: teks = "info"): teks {
    balek "[${tingkat}] ${isi}";
}

omong(pesen(isi: "mlaku", tingkat: "debug")); // [debug] mlaku
omong(pesen(isi: "halo"));                    // [info] halo
```

Named arguments work for top-level functions and Python calls; class
methods are positional. A parameter can be skipped by name only when every
parameter after it is also omitted.

`balek` returns a value. Parameter and return annotations are optional;
unannotated return types are inferred from returned expressions where possible.

Parameters can have defaults and the last parameter can be variadic:

```amb
gawe tambah(a: angka, b: angka = 10): angka {
    balek a + b;
}

gawe jumlah(...xs: angka): angka {
    muwani total = 0;
    coli x ing xs {
        total += x;
    }
    balek total;
}

omong(tambah(5));      // 15
omong(jumlah(1, 2, 3)); // 6
```

A default expression may use earlier parameters. Parameters after a default
must also have defaults. A variadic parameter must be last and is bound as an
array inside the function.

### Control Flow

```amb
nek x > 10 {
    omong("gedhe");
} lekora x > 5 {
    omong("sedhengan");
} nekora {
    omong("cilik");
}
```

```amb
muwani i = 0;
muter i < 5 {
    i += 1;
}

nganti i >= 3 {
    i += 1;
}

coli x ing [10, 20, 30] {
    omong(x);
}

coli i, x ing [10, 20, 30] {
    omong(i + ": " + x);
}
```

- `muter` is a while loop.
- `nganti` is a do-until loop.
- `coli` iterates arrays, text, objects, or ranges.
- `mandek` breaks; `skip` continues.

Pattern matching:

```amb
cocok x {
    nalika 1 {
        omong("siji");
    }
    nalika 2, 3 {
        omong("loro utawa telu");
    }
    nalika kosong {
        omong("kosong");
    }
    nekora {
        omong("liya");
    }
}
```

Patterns can bind values, destructure arrays and objects, and carry guards:

```amb
cocok nilai {
    nalika [a, b] {
        omong("loro: " + a + ", " + b);
    }
    nalika {jeneng: j, umur: u} {
        omong(j + "=" + u);
    }
    nalika n nek n > 10 {
        omong("gedhe " + n);
    }
    nalika n {
        omong("kecil " + n);
    }
}
```

Binding patterns cannot be combined with comma-separated alternatives in the
same arm.

Loops can be labeled. `mandek ing <label>` and `skip ing <label>` are
unambiguous because the label follows `ing`:

```amb
luar: coli i ing 0..3 {
    dalam: coli j ing 0..3 {
        nek j == 1 {
            skip ing dalam;
        }
        nek i == 2 {
            mandek ing luar;
        }
        omong(i + "," + j);
    }
}
```

### Collections, Slices, and Ranges

```amb
muwani xs = [1, 2, 3];
dorong(xs, 4);
omong(xs[0]);
omong(dawa(xs));
omong(xs[1..3]);
omong(xs[..=1]);
omong(xs[2..]);

muwani o = {jeneng: "Amba", umur: 3};
omong(o.jeneng);
omong(o["umur"]);
o.umur = 4;

coli n ing 1..=3 {
    omong(n);
}
```

### Classes

```amb
golongan Kewan {
    umum muwani jeneng: teks = "?";
    umum saklek kaki: angka = 4;
    pribadi muwani rahasia: teks = "diam";

    umum gawe anyar(j: teks) {
        iki.jeneng = j;
    }

    umum gawe suara(): teks {
        balek iki.jeneng + " nggawe swara";
    }
}

golongan Kucing warisan Kewan {
    umum muwani warna: teks = "ireng";

    umum gawe anyar(j: teks, w: teks) {
        turunan(j);
        iki.warna = w;
    }

    umum gawe suara(): teks {
        balek iki.jeneng + " ngeong";
    }
}

muwani k = anyar Kucing("Tom", "abu");
omong(k.suara());
omong(k.warna);
```

- `golongan` declares a class.
- `warisan` expresses inheritance.
- `anyar` is the constructor; `iki` is `this`; `turunan` is `super`.
- Access modifiers: `umum`, `pribadi`, `terlindungi`.

### Enums

```amb
pilihan Warna {
    Abang,
    Ijo,
    Biru
}

muwani w: Warna = Warna.Ijo;
omong(w == Warna.Ijo);

cocok w {
    nalika Warna.Abang {
        omong("abang");
    }
    nalika Warna.Ijo {
        omong("ijo");
    }
    nekora {
        omong("biru");
    }
}
```

- `pilihan` declares a nominal enum; variants are accessed as `Nama.Varian`.
- Enums are a distinct static type, not `angka`, even though the runtime
  currently encodes variants as integers.
- Enum values can be annotated, compared, matched, exported, imported, and used
  as a variable default.
- Use `cocok` to render a human-readable variant name.

### Modules

`pustaka/math.amb`:

```amb
paket math;

ekspor saklek jawaban = 42;

ekspor gawe pinggih(n: angka): angka {
    balek n * 2;
}

gawe rahasia(): angka {
    balek 99;
}
```

Main file:

```amb
gawe "pustaka/math.amb" minangka mt;

omong(mt.jawaban);
omong(mt.pinggih(21));
```

- `paket` names a module.
- `gawe "path"` loads an Ambalang library; `minangka` assigns an alias.
  (`impor "path"` remains accepted as a legacy spelling.)
- `ekspor` exposes declarations.
- Import cycles and duplicate package names are rejected.

### Python Libraries

`rodok` imports a real Python module. The interpreter is embedded lazily, and
the module then behaves like a normal Ambalang value:

```amb
rodok openai;
rodok numpy minangka np;

muwani xs = np.array([1, 2, 3]);
omong(np.sum(xs));
```

Any module installed for the system Python - standard library or pip package -
can be used. Field access, calls, indexing, assignment, iteration, truth tests,
and printing are dispatched to Python for these values.

### Header Libraries (`.sirah`)

A `.sirah` file is an Ambalang header, like `.h`/`.hpp` in C/C++. It declares
the public surface while the paired `.amb` file provides the bodies:

```amb
// pustaka/sapa.sirah
paket sapa;

ekspor gawe salam(jeneng: teks): teks;
ekspor gawe cacah(n: angka): angka;
```

```amb
// pustaka/sapa.amb
gawe salam(jeneng: teks): teks {
    balek "Sugeng rawuh, ${jeneng}!";
}

gawe cacah(n: angka): angka {
    muwani total = 0;
    coli i ing 1..=n {
        total += i;
    }
    balek total;
}
```

```amb
gawe "pustaka/sapa.sirah" minangka sapa;
omong(sapa.salam("Amba"));
```

- A declaration is `gawe f(...): tipe;` without a body.
- The loader pairs `foo.sirah` with `foo.amb`; when importing `"foo"` the header
  is preferred if both exist.
- Arity, annotated parameter types, return type, and `barengan` must agree
  between declaration and implementation.
- A `.sirah` file may also contain full definitions, making it a
  header-only library.

### Errors and Async

```amb
coba {
    omong("awal");
    ambyar("rusak saka program");
} tangkep e {
    omong("ketangkep: " + e);
} akhir {
    omong("akhir wis mlaku");
}
```

```amb
barengan gawe kerja(n: angka): angka {
    sabar(30);
    balek n * 2;
}

muwani p = kerja(21);
omong("asil: " + enteni p);

muwani q = janji(5);
omong("jenis: " + opo p);
```

- `coba` protects a block; `tangkep` catches; `akhir` cleans up.
- `ambyar` throws; `mumet` raises a fatal error.
- `barengan gawe` declares an async function.
- `enteni` awaits a promise; `janji(value)` wraps a resolved value.
- The runtime implements promises with pthreads, not a full async scheduler.

### Memory and Borrowing

Safe references:

```amb
muwani x = 10;
{
    muwani p = pinjam x;
    omong(referensi p);
}

{
    muwani q = pinjam muwani x;
    tulis(q, 20);
    omong(referensi q);
}
omong(x);
```

Raw pointers are explicit:

```amb
muwani x = 1;
baku {
    muwani p = alamat x;
    tulis(p, 2);
    omong(referensi p);
}
omong(x);
```

- `pinjam x` creates a shared borrow.
- `pinjam muwani x` creates an exclusive borrow.
- `referensi p` dereferences a borrow or raw pointer.
- `tulis(p, value)` writes through a mutable borrow or raw pointer.
- `alamat x` takes a raw address.
- `alokasi(n)` and `bebas(p)` manage raw memory.
- Raw-pointer operations require `baku`.

## Type System

Ambalang checks types statically, with inference and one deliberate gradual
escape hatch.

### Inference

- Local variables infer their type from the initializer.
- Once inferred, the type is fixed. Assigning text to an `angka` variable is an
  error.
- Array literals join their element types. An empty array starts as
  `larik<Unknown>`.
- Function return types are collected from `balek` expressions when no
  annotation is present.
- Unannotated parameters are `Unknown`, compatible with every type. Call-site
  annotations and body usage still constrain them.

### Compatibility

- `Unknown` is compatible with all types.
- `kosong` is distinct from `angka`, `teks`, and class types.
- A subclass instance is compatible with its ancestor type.
- Arrays and promises compare element types.
- A mutable borrow can be used where a shared borrow is expected; the reverse
  is rejected.

### What the Checker Validates

- Initializers and assignments.
- Function and method arity and argument types.
- Constructor arguments.
- Return values.
- Field and method lookup through inheritance.
- Array indexing, slicing, and iteration.
- Membership tests.
- Built-in argument types.
- Casts and `opo` (type-of).
- `match` pattern compatibility.
- Boolean conditions for `nek`, `muter`, and `nganti`.
- Promise and await types.

## Memory and Borrowing

Ambalang separates two concerns.

### Managed Values

Strings, arrays, objects, and class instances are runtime values. The runtime
keeps them alive for the process lifetime using an arena-style strategy. They do
not require manual `free`.

### Checked References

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

`baku` does not disable the type checker or borrow checker. It only permits
raw-pointer creation, dereference, write, and free. Raw memory is manual and
intended for low-level or FFI-like work.

## Built-in Functions

Built-ins are ordinary names, not reserved keywords. User declarations shadow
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

`tulis` on a raw pointer requires `baku`; on a safe borrow it requires
`pinjam muwani`.

### Text

| Built-in | Description |
| --- | --- |
| `gedhe(text)` | Uppercase ASCII text. |
| `cilik(text)` | Lowercase ASCII text. |
| `trim(text)` | Remove leading and trailing whitespace. |
| `pecah(text, separator)` | Split text into an array of text. |
| `gabung(array, separator)` | Join array values into text. |
| `ganti(text, from, to)` | Replace every occurrence. |
| `golek(text, part)` | Byte index of `part`, or `-1`. |
| `wiwiti(text, prefix)` | Whether `text` starts with `prefix`. |
| `pungkasan(text, suffix)` | Whether `text` ends with `suffix`. |
| `angka_dari(text)` | Parse text as an integer. |
| `desimal_dari(text)` | Parse text as a decimal. |

### Numeric

| Built-in | Description |
| --- | --- |
| `akar(x)` | Square root. |
| `mutlak(x)` | Absolute value. |
| `lantai(x)` | Floor as an integer. |
| `langit(x)` | Ceiling as an integer. |
| `bulat(x)` | Round to the nearest integer. |
| `min(a, b)` | Smaller numeric value. |
| `maks(a, b)` | Larger numeric value. |
| `sin(x)`, `cos(x)`, `tan(x)` | Trigonometric functions. |
| `log(x)` | Natural logarithm. |
| `exp(x)` | Exponential. |

### Collections

| Built-in | Description |
| --- | --- |
| `urut(array)` | Sort an array in place and return it. |
| `balik(array)` | Reverse an array in place and return it. |
| `indeks(array, value)` | Index of a value, or `-1`. |
| `ana_kunci(object, key)` | Whether an object or instance has a key. |
| `jupuk(object, key)` | Value for a key, or `kosong`. |
| `buang_kunci(object, key)` | Remove a key; returns whether it existed. |

### Files, Environment, and Process

| Built-in | Description |
| --- | --- |
| `waca_berkas(path)` | Read a file as text. |
| `tulis_berkas(path, text)` | Write text to a file. |
| `ana_berkas(path)` | Whether a file exists. |
| `busak_berkas(path)` | Delete a file; returns success. |
| `argumen()` | Program arguments, excluding the executable name. |
| `env(name)` | Environment variable value, or `kosong`. |
| `set_env(name, value)` | Set an environment variable. |
| `direktori_kerja()` | Current working directory. |
| `ganti_direktori(path)` | Change the working directory. |

### Time and Randomness

| Built-in | Description |
| --- | --- |
| `wektu()` | Unix time in seconds. |
| `wektu_mili()` | Unix time in milliseconds. |
| `acak()` | Random decimal in `[0, 1)`. |
| `acak_rentang(min, max)` | Random integer in `[min, max)`. |
| `jalankan(cmd)` | Run a shell command; returns its exit code. |
| `jalankan_output(cmd)` | Run a shell command and return its captured stdout. |

### Python Bridge

The `py_*` built-ins embed the real CPython runtime through `dlopen`, so any
installed Python module (standard library or pip package) can be imported and
called. Python objects are referenced through integer handles, and values are
converted between the two runtimes:

| Ambalang | Python |
| --- | --- |
| `angka` | `int` |
| `desimal` | `float` |
| `logika` | `bool` |
| `teks` | `str` |
| `larik` | `list` |
| `objek` | `dict` |
| `kosong` | `None` |

| Built-in | Description |
| --- | --- |
| `py_impor(nama)` | Import a module; returns a handle. |
| `py_panggil(handle, nama, args)` | Call an attribute with an array of arguments. |
| `py_ambil(handle, nama)` | Read an attribute or dictionary key. |
| `py_set(handle, nama, nilai)` | Write an attribute or dictionary key. |
| `py_nilai(handle)` | Convert a Python value to an Ambalang value. |
| `py_teks(handle)` | Convert a Python value with `str()`. |
| `py_eval(kode)` | Evaluate an expression; returns a handle. |
| `py_eksekusi(kode)` | Execute statements for their side effects. |
| `py_lepas(handle)` | Drop a handle and release its reference. |
| `py_panggil_kw(handle, nama, args, kwargs)` | Call an attribute with positional and keyword arguments. |
| `py_ana(handle, nama)` | Whether an attribute exists (`hasattr`). |
| `py_jenis(handle)` | Type name of a Python value. |

Native Ambalang syntax is preferred:

```amb
rodok json minangka j;

muwani data = j.loads("{\"a\": 1, \"b\": [2, 3]}");
omong(data["a"]);          // indeks
data["c"] = 9;            // set indeks
omong(j.dumps(data));     // metode
```

`rodok modul [minangka alias]` binds a Python module to an ordinary
Ambalang name (the alias defaults to the last dotted segment). Field access, calls, indexing, assignment, iteration, truth
tests, and printing are dispatched to Python when the value is a Python object,
so the code reads like normal Ambalang. The explicit built-ins remain
available:

```amb
muwani json = py_impor("json");
muwani data = py_panggil(json, "loads", ["{\"a\": 1}"]);
omong(py_nilai(py_ambil(data, "a")));
py_lepas(json);
```

If `libpython` is not present, calling a `py_*` built-in raises a normal
Ambalang error that `coba`/`tangkep` can catch. Set `AMBALANG_PYTHON_LIB` to
an explicit shared-library path when automatic discovery fails. The bridge is
intended for single-threaded use.

## Standard Library

The standard library is written in Ambalang and embedded into the compiler.
Imports under `std/` resolve even when the working directory is somewhere else:

```amb
impor "std/json.amb" minangka json;
impor "std/math/basic.amb" minangka mt;

omong(json.stringify({skor: mt.gcd(12, 18)}));
omong(json.parse("{\"a\":1}").a);
```

Modules declare unique package names such as `std_json`, so importers should
choose their own short alias with `minangka`.

### Core

| Module | Contents |
| --- | --- |
| `std/core/types.amb` | Type predicates (`iku_angka`, `iku_teks`, ...), constants. |
| `std/core/conversion.amb` | Safe and checked conversions between primitive types. |
| `std/core/option.amb` | `Opsi` values with `saka` and `kosong_opsi`. |
| `std/core/result.amb` | `Asil` values with `sukses` and `gagal`. |

### Text and Data

| Module | Contents |
| --- | --- |
| `std/text.amb` | Capitalization, title case, repeat, padding, slicing, reversal, truncation. |
| `std/text/template.amb` | `{kunci}` template rendering and HTML escaping. |
| `std/text/slug.amb` | Slug, snake, kebab, camel, and Pascal case conversion. |
| `std/text/markdown.amb` | Minimal Markdown to HTML conversion. |
| `std/text/wrap.amb` | Word wrapping and left/center/right alignment. |
| `std/text/format.amb` | Thousands separators, fixed decimals, percent, ordinals, byte sizes. |
| `std/text/roman.amb` | Roman numeral conversion both ways. |
| `std/crypto/caesar.amb` | Caesar, Vigenere, and XOR helpers (not secure cryptography). |
| `std/encoding/base32.amb` | Base32 encoding and decoding (RFC 4648). |
| `std/encoding/varint.amb` | LEB128 varint encoding and decoding. |
| `std/validasi.amb` | Emptiness, email, URL, integer, range, and choice checks. |
| `std/encoding/hex.amb` | Hexadecimal encoding and decoding over byte arrays. |
| `std/net/url.amb` | URL encoding, query parsing, and query building. |
| `std/hash.amb` | DJB2, FNV-1a, hexadecimal formatting. |
| `std/base64.amb` | Base64 encoding and decoding over raw bytes. |
| `std/csv.amb` | Quoted CSV parsing and serialization. |
| `std/json.amb` | Recursive JSON parser and serializer. |

### Mathematics

| Module | Contents |
| --- | --- |
| `std/math/basic.amb` | Constants, GCD/LCM, factorial, Fibonacci, primality, mean, median, mode, range. |
| `std/math/random.amb` | Choice, shuffle, sampling, dice, weighted choice. |
| `std/math/vector.amb` | Vector addition, subtraction, scaling, dot product, length, cross product. |
| `std/math/matrix.amb` | Transpose, multiply, identity, addition, scaling. |
| `std/math/geometry.amb` | Distance, circle and triangle area, hypotenuse, angles, polygon area. |
| `std/math/stats.amb` | Mean, variance, standard deviation, percentile, correlation, z-score. |
| `std/math/fraction.amb` | Exact fractions with add, subtract, multiply, divide, and decimal conversion. |
| `std/math/complex.amb` | Complex numbers with arithmetic, magnitude, angle, and formatting. |
| `std/math/number_theory.amb` | Prime sieve, factorization, modular power/inverse, phi, divisors. |
| `std/math/interpolasi.amb` | Clamp, lerp, range mapping, smoothstep, rounding. |

### Collections

| Module | Contents |
| --- | --- |
| `std/collections/array.amb` | Sum, mean, unique, zip, enumerate, chunk, flatten, frequency, grouping. |
| `std/collections/map.amb` | Entries, values, merge, pick, omit, invert. |
| `std/collections/set.amb` | `Himpunan` class with union, intersection, and difference. |
| `std/collections/stack.amb` | `Tumpukan` class. |
| `std/collections/queue.amb` | `Antrian` class. |
| `std/collections/heap.amb` | `TumpukanCilik` binary min-heap. |
| `std/collections/lru.amb` | `Lru` cache with capacity-based eviction. |
| `std/collections/graph.amb` | Directed graphs with BFS, DFS, and topological ordering. |
| `std/collections/bitset.amb` | `BitSet` class with set, clear, test, and count. |
| `std/collections/trie.amb` | `Trie` class with insert, lookup, prefix search, and enumeration. |
| `std/collections/disjoint_set.amb` | `DisjointSet` union-find with path compression. |
| `std/collections/ring.amb` | `Ring` fixed-capacity circular buffer. |
| `std/algo/urut.amb` | Bubble, insertion, merge, and quick sort. |
| `std/algo/golek.amb` | Binary search, lower bound, KMP, and all-match search. |
| `std/algo/dinamis.amb` | LCS, edit distance, knapsack, LIS, and coin change. |
| `std/algo/kompresi.amb` | Run-length encoding for text and arrays. |
| `std/algo/regex_lite.amb` | Small regex engine: `.`, `*`, `+`, `?`, sets, anchors. |
| `std/algo/sudoku.amb` | 9x9 Sudoku solver and validator. |
| `std/net/ip.amb` | IPv4 validation, conversion, private ranges, and CIDR checks. |
| `std/iter.amb` | Ranges with steps, enumerate, zip, cycle, accumulate, pairing. |

### I/O and System

| Module | Contents |
| --- | --- |
| `std/io/console.amb` | Input, output, error output, line drawing. |
| `std/io/file.amb` | Read, write, line-based files, append, delete. |
| `std/io/path.amb` | Join, basename, dirname, extension, absolute check. |
| `std/system/environment.amb` | Environment variables, arguments, working directory. |
| `std/otomatisasi.amb` | Shell automation: run commands, capture output, scripts, file discovery. |
| `std/datetime.amb` | Epoch conversion, ISO formatting, current date/time. |
| `std/uuid.amb` | UUID v4 and short IDs. |
| `std/log.amb` | Leveled logging. |
| `std/test.amb` | Assertions and a test summary. |

`examples/14_std.amb` exercises the library end to end.
`examples/18_pustaka_luwih.amb` exercises the geometry, statistics, heap, LRU,
hex, URL, validation, and template modules.
`examples/17_python.amb` demonstrates the optional Python bridge.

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

### Front End

- `src/lexer.rs` tokenizes identifiers, numbers, strings, comments, and
  operators. Hyphenated words are never fused.
- `src/parser.rs` is a recursive-descent parser with explicit precedence.
- `src/ast.rs` defines spans, statements, expressions, patterns, and items.
- `src/program.rs` loads imports, canonicalizes paths, detects cycles, builds
  symbol tables, resolves type aliases and classes, and orders modules.
- `src/types.rs` performs type checking and inference.
- `src/borrow.rs` checks reference aliasing and lifetimes.
- `src/lang.rs` owns the keyword, built-in, and type-name vocabulary.
- `src/pustaka.rs` embeds the `std/` modules and resolves virtual standard
  library paths.
- `src/error.rs` formats diagnostics, including source snippets when the
  source is available.

### C Backend

- `src/codegen.rs` lowers the checked AST to C.
- The runtime is embedded as an amalgamation generated by `build.rs`.
- Generated code is compiled with `cc -std=gnu11 -O2 -pthread ... -lm`.
- `emit-c` output is standalone: it contains the runtime and needs no
  Ambalang-specific headers.

### WGSL Backend

- `src/wgsl.rs` lowers a restricted numeric subset to WGSL.
- Unsupported constructs produce explicit diagnostics.

## Runtime Architecture

The C runtime is modular at the source level:

```text
runtime/include/ambalang/
  runtime.h    umbrella header and standard includes
  value.h      AmbaValue, AmbaKind, forward declarations
  string.h     AmbaString
  array.h      AmbaArray, AmbaMap, AmbaMapEntry
  memory.h     AmbaPointer
  async.h      AmbaPromise
  object.h     classes, instances, field/method metadata
  error.h      AmbaTryState
```

```text
runtime/src/
  value.c      value constructors
  error.c      exceptions and try/catch
  string.c     strings, buffers, formatting, printing
  array.c      arrays and maps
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
  system.c     time and randomness
  python.c     optional CPython bridge loaded with dlopen/dlsym
```

`build.rs` expands local header includes and concatenates the headers and C
modules in dependency order into `$OUT_DIR/runtime_amalgam.c`. `codegen.rs`
embeds that file with `include_str!`.

This keeps the repository modular while preserving a single-file C output.

## WGSL Backend

`emit-wgsl` supports a deliberately small numeric subset.

### Supported

- Top-level, non-async functions.
- Annotated parameters and return type of `angka` or `desimal`.
- At least one parameter.
- A return on every path.
- Integer and float literals, booleans.
- Local variables with initializers.
- `nek`, `muter`, `coli` over integer ranges, `mandek`, `skip`, and `balek`.
- Assignments, including compound assignments.
- Arithmetic, comparison, logical, and bitwise operators.
- Numeric built-ins: `akar`, `mutlak`, `lantai`, `langit`, `bulat`, `min`,
  `maks`, `sin`, `cos`, `tan`, `log`, and `exp`.
- Direct calls to other supported functions.
- Casts to `angka` and `desimal`.

### Rejected

- Recursion.
- Text, arrays, objects, classes, methods, promises, pointers, and borrows.
- `cocok`, labeled loops, and default/variadic parameters.
- `ing` membership.
- Async functions.
- Unannotated numeric signatures.
- Dynamic field or index access.

Each selected function becomes a `@compute @workgroup_size(1)` entry point.
Its input storage buffer contains `N` values per invocation, where `N` is the
number of parameters. Its output buffer contains one value per invocation.

Example:

```sh
ambalang emit-wgsl examples/12_wgsl.amb --fungsi tambah
```

The generated WGSL is portable compute output. A GPU runtime, pipeline builder,
and shader validator are not part of this repository yet.

## Project Layout

```text
ambalang/
├── Cargo.toml
├── Cargo.lock
├── build.rs
├── install.sh
├── uninstall.sh
├── packaging/
│   ├── version.sh
│   ├── linux/
│   │   ├── build-deb.sh
│   │   ├── build-rpm.sh
│   │   ├── build-tarball.sh
│   │   ├── build-appimage.sh
│   │   ├── PKGBUILD
│   │   ├── APKBUILD
│   │   ├── ambalang.spec
│   │   └── ambalang.1
│   ├── windows/
│   │   ├── build.ps1
│   │   ├── build-nsis.sh
│   │   ├── build-wixl.sh
│   │   ├── ambalang.iss
│   │   ├── ambalang.nsi
│   │   └── ambalang.wxs
│   └── macos/
│       ├── build-dmg.sh
│       ├── build-pkg.sh
│       ├── udif.py
│       ├── install.command
│       └── ambalang.rb
├── README.md
├── .gitignore
├── public/
│   └── logo.png
├── src/
│   ├── main.rs
│   ├── cli.rs
│   ├── lang.rs
│   ├── lexer.rs
│   ├── parser.rs
│   ├── ast.rs
│   ├── program.rs
│   ├── types.rs
│   ├── borrow.rs
│   ├── codegen.rs
│   ├── wgsl.rs
│   ├── pustaka.rs
│   └── error.rs
├── std/
│   ├── core/
│   │   ├── types.amb
│   │   ├── conversion.amb
│   │   ├── option.amb
│   │   └── result.amb
│   ├── collections/
│   │   ├── array.amb
│   │   ├── map.amb
│   │   ├── set.amb
│   │   ├── stack.amb
│   │   ├── queue.amb
│   │   ├── heap.amb
│   │   ├── lru.amb
│   │   ├── graph.amb
│   │   ├── bitset.amb
│   │   └── trie.amb
│   ├── math/
│   │   ├── basic.amb
│   │   ├── random.amb
│   │   ├── vector.amb
│   │   ├── matrix.amb
│   │   ├── geometry.amb
│   │   ├── stats.amb
│   │   ├── fraction.amb
│   │   └── complex.amb
│   ├── encoding/
│   │   └── hex.amb
│   ├── net/
│   │   └── url.amb
│   ├── text/
│   │   ├── template.amb
│   │   ├── slug.amb
│   │   └── markdown.amb
│   ├── algo/
│   │   ├── urut.amb
│   │   ├── golek.amb
│   │   └── dinamis.amb
│   ├── crypto/
│   │   └── caesar.amb
│   ├── io/
│   │   ├── console.amb
│   │   ├── file.amb
│   │   └── path.amb
│   ├── system/
│   │   └── environment.amb
│   ├── text.amb
│   ├── validasi.amb
│   ├── otomatisasi.amb
│   ├── iter.amb
│   ├── hash.amb
│   ├── base64.amb
│   ├── csv.amb
│   ├── json.amb
│   ├── datetime.amb
│   ├── uuid.amb
│   ├── sort.amb
│   ├── log.amb
│   └── test.amb
├── runtime/
│   ├── include/ambalang/
│   │   ├── runtime.h
│   │   ├── value.h
│   │   ├── string.h
│   │   ├── array.h
│   │   ├── memory.h
│   │   ├── async.h
│   │   ├── object.h
│   │   └── error.h
│   └── src/
│       ├── value.c
│       ├── error.c
│       ├── string.c
│       ├── array.c
│       ├── convert.c
│       ├── operator.c
│       ├── io.c
│       ├── pointer.c
│       ├── async.c
│       ├── object.c
│       ├── numeric.c
│       ├── text.c
│       ├── collection.c
│       ├── file.c
│       ├── env.c
│       ├── system.c
│       └── python.c
├── conto/
│   ├── 01_gaya_anyar.amb
│   ├── 02_python.amb
│   ├── 03_sirah.amb
│   ├── 04_tanpa_koma.amb
│   └── pustaka/
│       ├── sapa.sirah
│       └── sapa.amb
├── examples/
│   ├── 01_halo.amb
│   ├── ...
│   ├── 12_wgsl.amb
│   ├── 12_wgsl.wgsl
│   ├── 13_pustaka.amb
│   ├── 14_std.amb
│   ├── 15_pilihan.amb
│   ├── 16_gaya.amb
│   ├── 17_python.amb
│   ├── 18_pustaka_luwih.amb
│   └── pustaka/math.amb
├── shaders/
│   ├── compute/
│   │   ├── vector_add.wgsl
│   │   └── matrix_multiply.wgsl
│   └── graphics/
│       ├── basic_vertex.wgsl
│       └── basic_fragment.wgsl
├── grammars/ambalang/
│   ├── package.json
│   ├── LICENSE
│   └── syntaxes/ambalang.tmLanguage.json
├── contrib/linguist/
│   ├── Ambalang.yml
│   ├── README.md
│   └── samples/Ambalang/*.amb
└── tests/
    ├── language.rs
    └── tooling.rs
```

## Examples

| File | Demonstrates |
| --- | --- |
| `examples/01_halo.amb` | Printing text. |
| `examples/02_dasar.amb` | Variables, arithmetic, arrays, functions, objects. |
| `examples/03_kontrol.amb` | Conditionals, loops, break/continue, boolean logic. |
| `examples/04_kesalahan.amb` | Try/catch/finally and returns through finally. |
| `examples/05_oop.amb` | Classes, inheritance, constructors, access modifiers. |
| `examples/06_modul.amb` | Imports, exports, aliases, and cross-module calls. |
| `examples/07_async.amb` | Async functions, promises, await, and type-of. |
| `examples/08_cocok.amb` | Pattern matching. |
| `examples/09_memori.amb` | Shared/mutable borrows and a `baku` block. |
| `examples/10_tipe.amb` | Type aliases, casts, checked casts, and type-of. |
| `examples/11_iterasi.amb` | For-each over arrays, objects, ranges, and slices. |
| `examples/12_wgsl.amb` | Numeric functions suitable for WGSL generation. |
| `examples/13_pustaka.amb` | Text, math, collection, time, and random built-ins. |
| `examples/14_std.amb` | The embedded `std/` library across core, text, math, collections, I/O, encoding, and system modules. |
| `examples/15_pilihan.amb` | Nominal enums, variant access, and exhaustive-style matching. |
| `examples/16_gaya.amb` | Mixed style: `:=`, `${...}` interpolation, Python-style iteration, Lua-style tables. |
| `examples/17_python.amb` | The optional Python bridge: import, call, convert, and release handles. |
| `examples/18_pustaka_luwih.amb` | Geometry, statistics, heap, LRU, hex, URL, validation, and template modules. |

The `conto/` directory collects programs in the newest syntax (`coli`,
`rodok`, `gawe` imports, and `.sirah` libraries).

Run all examples:

```sh
for f in examples/*.amb conto/*.amb; do
    ./target/debug/ambalang run "$f"
done
```

## Language Tooling

- **TextMate grammar:** `grammars/ambalang`, scope `source.ambalang`, MIT.
- **Linguist submission package:** `contrib/linguist` contains the ready-to-paste
  `languages.yml` entry, representative MIT-licensed samples, and the upstream
  PR steps.
- **Proposed GitHub color:** `#0B6E8A` (sea blue).

GitHub only displays a custom language after
[`github-linguist/linguist`](https://github.com/github-linguist/linguist)
accepts it. A repository cannot register an unknown language through
`.gitattributes` alone. The submission package prepares that upstream change;
the detection itself depends on the Linguist PR being merged and deployed.

## Quality and Testing

Build:

```sh
cargo build
```

Run the test suite:

```sh
cargo test
```

The suite includes unit tests for the lexer and language vocabulary plus
end-to-end tests for type errors, borrow errors, raw-pointer gating, built-in
shadowing, `lekora` parsing, WGSL generation, and the WGSL golden example.

Ambalang programs can use the same runner convention. Name a file
`*_test.amb` and make it exit nonzero on failure:

```amb
// tests/aritmetika_test.amb
impor "std/test.amb" minangka t;

t.padha(2 + 2, 4, "penjumlahan");
t.bener(3 > 2, "perbandingan");
wis t.ringkesan();
```

```sh
ambalang test              # kabeh *_test.amb ing direktori saiki
ambalang test tests/       # mung ing direktori tests/
```

Run one example:

```sh
./target/debug/ambalang run examples/05_oop.amb
```

Regenerate the WGSL golden file after intentional backend changes:

```sh
./target/debug/ambalang emit-wgsl examples/12_wgsl.amb -o examples/12_wgsl.wgsl
```

Inspect generated C:

```sh
./target/debug/ambalang emit-c examples/02_dasar.amb > /tmp/program.c
cc -std=gnu11 -O2 -pthread /tmp/program.c -lm -o /tmp/program
/tmp/program
```

When changing the runtime, edit the modular files under `runtime/`; `build.rs`
picks them up automatically and rebuilds the amalgamation.

## Design Tradeoffs

Ambalang deliberately chooses a few conservative positions:

- **Static front end, dynamic runtime representation.** The checker proves
  relationships at compile time, while `AmbaValue` keeps the runtime simple.
  Annotated boundaries still receive runtime checks.
- **Gradual `Unknown` for unannotated parameters.** This avoids whole-program
  inference while keeping local inference precise.
- **Arena-managed heap values.** This trades deterministic destruction for
  simplicity. Raw allocation remains available in `baku`.
- **Reference-level borrowing, not full move semantics.** The borrow checker
  protects storage references without requiring lifetime syntax.
- **A narrow WGSL subset.** The backend emits correct compute shaders for what
  it supports and rejects the rest explicitly.

## Limitations

- Unannotated function parameters are gradual, not fully inferred across all
  call sites.
- No generics, traits, interfaces, or operator overloading.
- Enum variants are encoded as integers at runtime; use `cocok` to render a
  readable name.
- No move semantics; heap values are arena-managed.
- No GPU runtime, pipeline builder, or shader validator.
- No bytecode VM, LLVM backend, or native IR optimizer.
- The embedded standard library (61 modules) is still growing; there is no
  package manager, language server, or formatter.
- The Python bridge requires a CPython shared library at runtime, is
  single-threaded, and exposes handles rather than automatic reference
  counting; call `py_lepas` for long-lived objects.
- Debugging is source-level through `--debug` builds and external tools such as
  `gdb`/`lldb`; there is no built-in interactive debugger or breakpoint UI.
- `check` invokes the C compiler after the front end.
- Async uses pthreads and promises, not a full asynchronous scheduler.

## Roadmap

| Horizon | Work |
| --- | --- |
| Now | Keep the C and WGSL backends correct; grow tests and examples. |
| Next | Expand WGSL to arrays, structs, workgroup memory, and validation. |
| Next | Add an intermediate representation, verifier, and optimization passes. |
| Later | Standard library, package management, formatting, LSP, and debugging. |
| Later | Deeper ownership analysis and additional native backends. |

## Contributing

Contributions are welcome. Keep the suite green:

```sh
cargo test
for f in examples/*.amb; do ./target/debug/ambalang run "$f"; done
```

Prefer real, tested modules over empty scaffolding. If you change the WGSL
backend intentionally, regenerate the golden file and include it in the change.

## License

MIT. See `Cargo.toml` for the license declaration.
