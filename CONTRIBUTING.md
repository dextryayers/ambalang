# Contributing to Ambalang

Matur nuwun for helping improve Ambalang. This guide covers the development
environment, the quality bar, and the paths a change usually takes.

## Ways to contribute

- **Bug reports** with a minimal `.amb` reproduction, the command used, and
  the expected/actual output.
- **Compiler and runtime fixes** in Rust (`src/`) or C (`runtime/`).
- **Standard library modules** under `std/`.
- **Documentation and examples** (`README.md`, `examples/`, `conto/`,
  `packaging/README.md`).
- **Packaging and platform support** (`packaging/`).
- **Benchmarks** (`bench/`).

For large language changes, open an issue first so the design can be
discussed before the implementation effort is spent.

## Development environment

Requirements:

- Rust stable (edition 2021; tested with 1.85).
- A C compiler with GNU C11 support: `cc` on Linux/macOS, MinGW-w64 `gcc` or
  `clang` on Windows.
- pthreads, libm, and libdl on Linux.
- Optional: a CPython 3 shared library for the `py_*` bridge.

```sh
git clone <repository-url> ambalang
cd ambalang
cargo build --release
cargo test --release
```

The release binary is `target/release/ambalang`.

### Cross targets

```sh
rustup target add \
    i686-unknown-linux-gnu aarch64-unknown-linux-gnu \
    x86_64-pc-windows-gnu i686-pc-windows-gnu \
    x86_64-apple-darwin aarch64-apple-darwin
```

- **Linux aarch64:** `CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc`.
- **Linux i686:** requires a multilib C toolchain.
- **Windows:** MinGW-w64 provides `x86_64-w64-mingw32-gcc` and
  `i686-w64-mingw32-gcc`.
- **macOS from Linux:** a cross-linker is required. One option is Zig:

  ```sh
  #!/bin/sh
  exec zig cc -target aarch64-macos "$@"
  ```

  ```sh
  CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER=/path/to/wrapper \
      cargo build --release --target aarch64-apple-darwin
  ```

Cross-compiled binaries are checked for format only; native execution still
has to happen on the target OS or in CI.

## Repository map

| Path | Responsibility |
| --- | --- |
| `src/lexer.rs` | Tokens, literals, comments, interpolation |
| `src/parser.rs` | Recursive-descent parser, precedence, nesting limit |
| `src/ast.rs` | Spans, expressions, statements, patterns, items |
| `src/program.rs` | Import loading, cycle detection, symbol tables, module order |
| `src/types.rs` | Type checking and inference |
| `src/borrow.rs` | Borrow aliasing and lifetime checks |
| `src/codegen.rs` | C backend |
| `src/wgsl.rs` | WGSL backend |
| `src/lang.rs` | Keyword and built-in vocabulary |
| `src/pustaka.rs` | Embedded standard library registry |
| `src/paket.rs` | Path-dependency manifests, resolution, lockfiles |
| `src/fmt.rs` | Source formatter (`ambalang fmt`) |
| `src/optimize.rs` | Semantics-preserving AST optimizations |
| `src/error.rs` | Diagnostics and source snippets |
| `src/main.rs`, `src/cli.rs` | CLI commands and output |
| `runtime/include/ambalang/` | Runtime headers |
| `runtime/src/` | Runtime implementation (amalgamated by `build.rs`) |
| `std/` | Ambalang standard library |
| `tests/` | Language, tooling, stdlib, and robustness tests |
| `tools/` | Stdlib catalog and conformance helpers |
| `bench/` | Self-timing benchmark programs |
| `packaging/` | Linux, Windows, and macOS installers |

## Quality bar

A change is ready when:

1. `cargo build --release` has **zero warnings**.
2. `cargo test --release` passes.
3. `tools/stdlib-check.sh` passes if `std/` changed.
4. New behavior has a regression test.
5. Runtime changes are clean under ASan/UBSan; concurrency changes are clean
   under TSan.
6. Codegen/runtime changes still cross-compile to Windows and macOS.
7. `std/KATALOG.md` is regenerated if a std module was added or removed.
8. Documentation is updated when the public surface changes.

## Rust guidelines

- No external crates without prior discussion; the compiler is dependency-free.
- Return `Diag` for user errors instead of panicking. Malformed input must
  never crash the process.
- Respect the parser nesting limit (`MAX_NEST`) when adding recursive grammar.
- Keep spans on AST nodes that are used for diagnostics.
- Prefer small, focused modules and clear ownership over clever shortcuts.
- Preserve the Javanese command names and user-facing messages; new
  diagnostics should match the existing tone.
- Run `cargo test --release` for both the fast and the end-to-end suites.

## C runtime guidelines

- Put every OS/CRT difference in `runtime/include/ambalang/platform.h` and
  `runtime/src/platform.c`. Other modules call the portable `amba_*` wrapper.
- Windows paths and commands are UTF-8 at the language boundary; use the
  existing wide-character wrappers rather than `fopen`/`system`.
- Use `amba_size_add`/`amba_size_mul` before allocating from untrusted sizes.
- Error state and RNG state are thread-local. Shared mutable values (maps,
  arrays) are not synchronized; do not introduce new global mutable state.
- Keep the runtime amalgamation self-contained: `emit-c` output must compile
  without Ambalang-specific headers.

Sanitizer workflow:

```sh
printf '#!/bin/sh\nexec cc -fsanitize=address,undefined -fno-omit-frame-pointer -g "$@"\n' \
    > /tmp/cc-asan
chmod +x /tmp/cc-asan

ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=print_stacktrace=1 \
    CC=/tmp/cc-asan ./target/release/ambalang run examples/02_dasar.amb
```

For concurrency:

```sh
printf '#!/bin/sh\nexec cc -fsanitize=thread -fno-omit-frame-pointer -g "$@"\n' \
    > /tmp/cc-tsan
chmod +x /tmp/cc-tsan

CC=/tmp/cc-tsan ./target/release/ambalang run <program-async>
```

Note: leak detection is disabled because heap values intentionally live for
the process lifetime.

## Standard library contributions

1. Search `std/KATALOG.md` first; extend an existing module instead of
   duplicating it.
2. Create `std/<area>/<name>.amb` with a unique package name:

   ```amb
   paket std_<name>;

   ekspor gawe conto(x: angka): angka {
       balek x * 2;
   }
   ```

3. Export only the intended public surface with `ekspor`.
4. Avoid platform assumptions; use `std/system/platform.amb` when needed.
5. Add a test in `tests/stdlib_luas.rs` (or a new test file) that imports the
   module with a short alias and asserts real output.
6. Regenerate and check:

   ```sh
   tools/stdlib-index.sh
   tools/stdlib-check.sh
   ```

7. Document the module briefly in its leading comment; the catalog picks it up.

Modules are registered automatically: `build.rs` scans `std/**/*.amb`, so no
Rust registry edit is required.

## Language and compiler changes

A language feature usually touches the whole pipeline:

| File | What to update |
| --- | --- |
| `src/lang.rs` | Keyword/builtin vocabulary |
| `src/lexer.rs` | Tokens and literals |
| `src/ast.rs` | AST nodes and spans |
| `src/parser.rs` | Grammar, precedence, nesting guard |
| `src/program.rs` | Symbols, imports, type aliases, classes |
| `src/types.rs` | Type checking and inference |
| `src/borrow.rs` | Borrow rules for new expressions |
| `src/codegen.rs` | C lowering |
| `src/wgsl.rs` | WGSL support or an explicit rejection |
| `tests/language.rs` | Positive and negative tests |
| `README.md` | Syntax reference |

Guidelines:

- Keep the generated C self-contained.
- Prefer an explicit diagnostic over silent miscompilation.
- If the WGSL backend cannot support a construct, reject it clearly.
- Regenerate the WGSL golden file after intentional backend changes:

  ```sh
  ./target/release/ambalang emit-wgsl examples/12_wgsl.amb -o examples/12_wgsl.wgsl
  ```

## Testing

```sh
cargo test --release          # full Rust suite
tools/stdlib-check.sh        # every embedded std module
bench/run.sh                 # runtime benchmarks
packaging/build-all.sh       # all installers the host can build
```

Test conventions:

- Program tests run through the `ambalang` binary in a temporary directory.
- Assert both exit status and output; include a failure message with stderr.
- Name Ambalang test files `*_test.amb` when using `ambalang test`.
- For parser changes, add a malformed/deeply-nested case in
  `tests/robustness.rs`.
- For runtime changes, add a program that exercises the new path.

## Commit messages

Use a short imperative subject and a body explaining the why:

```text
feat: add std/data/xml parser
fix: guard map index against overflow
perf: index object maps with FNV-1a
docs: expand the syntax reference
test: cover async allocation stress
packaging: build dmg on Linux with UDIF trailer
```

Keep commits focused. Do not mix generated artifacts with source changes unless
the release process requires it.

## Pull request checklist

- [ ] Tests added or updated.
- [ ] `cargo test --release` passes.
- [ ] Zero compiler warnings.
- [ ] `tools/stdlib-check.sh` passes if `std/` changed.
- [ ] `std/KATALOG.md` regenerated if modules changed.
- [ ] Sanitizers clean if runtime/concurrency changed.
- [ ] Windows and macOS cross-compilation checked if codegen/runtime changed.
- [ ] Documentation updated.
- [ ] No secrets, credentials, or unrelated files included.

## Release process

1. Update the version in `Cargo.toml` only; every packaging script reads it
   through `packaging/version.sh`.
2. Run the full verification commands above.
3. Build the artifacts:

   ```sh
   packaging/build-all.sh
   ```

4. Commit and tag:

   ```sh
   git tag -a v<versi> -m "Ambalang <versi>"
   git push origin main
   git push origin v<versi>
   ```

5. The `v*` tag triggers `.github/workflows/release.yml`, which builds the
   platform packages and publishes the GitHub release. Local `dist/` artifacts
   can be uploaded with `gh release upload`.

## License

Ambalang is MIT-licensed. By contributing, you agree that your work is
distributed under the same license.
