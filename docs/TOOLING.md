# Tooling

## CLI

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
ambalang sintaks [jeneng]
ambalang doctor
ambalang version
ambalang help
```

## Formatter

```sh
ambalang fmt src/
ambalang fmt --check .
ambalang fmt --stdout main.amb
printf 'muwani  x=1;\n' | ambalang fmt -
```

Formatter iku konservatif: spasi, indentasi, lan baris kosong dirapikake; isi teks lan komentar ora diowahi.

## Package manager

```sh
ambalang paket init
ambalang paket tambah lib ../lib
ambalang paket pasang
ambalang paket dhaptar
ambalang paket wit
```

`ambalang.toml`:

```toml
[proyek]
jeneng = "app"
versi = "0.1.0"

[dependensi.lib]
path = "../lib"
versi = "^0.1.0"
```

`ambalang.lock` digawe dening `paket pasang` lan nyathet graph sing diresolusi.

## Debugger VS Code

Tambahkan konfigurasi launch:

```json
{
  "type": "ambalang",
  "request": "launch",
  "name": "Debug Ambalang",
  "program": "${file}",
  "stopOnEntry": false,
  "args": []
}
```

Sing didhukung: breakpoint baris, step/continue, stack frame sementara, local variables, lan evaluasi jeneng variabel. `stepOut` lan `pause` durung didhukung.

## Ekstensi lan VSIX

```sh
cd grammars/ambalang
node --test test
npx @vscode/vsce package --allow-missing-repository
code --install-extension ambalang-javanese-0.1.27.vsix
```

Fitur editor: completion, hover, signature help, outline, folding, go-to-definition, highlight referensi, link path impor, rename konservatif, quick fix, formatting (uga format-on-save opsional), diagnostics, lan DAP debugger.

Manifest:
- publisher `HanifAbdur`
- name `ambalang-javanese`
- displayName `Ambalang Javanese Language Support by HanifAbdur`
- version `0.1.27`

## Katalog sintaks

```sh
ambalang sintaks
ambalang sintaks kecirit
```

Sumber: `sintaks/<kategori>/<fitur>.toml`. Data sing padha disematake menyang compiler lan diekspor menyang `grammars/ambalang/syntax-data.json` kanggo ekstensi.

## Installer

Deleng [`../packaging/README.md`](../packaging/README.md).

```sh
packaging/build-all.sh
```

Artefak menyang `dist/`. macOS `.pkg` mbutuhake macOS; Windows ARM64 butuh toolchain cross ARM64.
