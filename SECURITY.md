# Security Policy

Ambalang is a hobby project built for fun, learning, and experimentation. It is
provided under the MIT license, without warranty. We still take memory-safety
and correctness reports seriously and will handle them in good faith.

## Supported versions

| Version | Supported |
| --- | --- |
| 0.1.27 (current) | Yes |
| Older versions | No; please retest on the current release |

Only the current release receives fixes. Rebuild from `main` or install the
latest package from `dist/`.

## Reporting a vulnerability

**Please do not open a public issue for a security problem.**

Preferred channel: a private GitHub Security Advisory at
<https://github.com/dextryayers/ambalang/security/advisories/new>.

Fallback: email the maintainer at <ytaniipid@gmail.com> with the subject
`[SECURITY] Ambalang`.

Include, if possible:

- Ambalang version (`ambalang version`) and OS/architecture.
- How it was installed (source, deb, rpm, AppImage, exe, msi, dmg).
- A minimal `.amb` reproduction or the exact command line.
- The observed result and why you believe it is a vulnerability.
- Whether the issue is memory corruption, a crash, a bypass of a language
  check, or something else.

Do **not** include exploits against systems you do not own, real credentials,
or private data.

## What to expect

This is a hobby project, so timelines are best effort:

- Acknowledgement: as soon as reasonably possible, normally within 7 days.
- Investigation and triage: we will confirm scope and severity.
- Fix: targeted for the current release; complex issues may take longer.
- Disclosure: coordinated with the reporter. We aim for a fix or mitigation
  within 90 days before public details.
- Credit: given in the advisory and release notes if you want it.

If you receive no acknowledgement after two weeks, please resend the report.

## In scope

Security-relevant areas of this repository:

- The Rust compiler front end (`src/`): lexer, parser, module loader, type
  checker, borrow checker, diagnostics.
- The C runtime (`runtime/`): memory management, strings, arrays/maps, pointers
  and borrows, promises/async, classes, file/environment/process built-ins,
  Python bridge.
- The generated C backend (`src/codegen.rs`) and the WGSL backend
  (`src/wgsl.rs`).
- The standard library (`std/`).
- Installers and packaging scripts (`packaging/`, `.github/workflows/`).
- Cross-platform path, command, and UTF-8/UTF-16 handling.

Examples of issues we want to hear about:

- Memory corruption, out-of-bounds access, use-after-free, double free, or
  integer overflow leading to unsafe behavior in the runtime or generated code.
- A borrow-checker or type-checker bypass that lets safe code violate the
  documented memory rules.
- A crash, panic, or stack overflow caused by malformed input to the compiler
  (outside the documented nesting limit, which produces a clean diagnostic).
- Escaping or mishandling of paths, shell arguments, or environment data in a
  way that turns untrusted input into unintended command execution.
- An installer that extracts outside its destination or executes an unintended
  program.

## Out of scope

- Running arbitrary Ambalang code is the point of the language: `jalankan`,
  file access, environment access, `baku` raw pointers, `alokasi`, and the
  Python bridge intentionally give programs the privileges of the user running
  them. There is no sandbox.
- A malicious `.amb` file that does something malicious is like a malicious
  shell script. Only report it if it escapes the documented privilege model or
  exploits a memory-safety bug.
- Resource exhaustion caused by intentionally huge allocations or infinite
  loops in user code.
- Vulnerabilities in third-party Python packages used through the bridge.
- Social engineering, spam, or content complaints. See the disclaimer in
  `README.md`.
- Missing code signing or notarization (tracked as release work, not a
  vulnerability).
- Findings that require an already-compromised machine or root access.

## Security model

Ambalang compiles to native code and runs with the user's full OS privileges.
Treat an `.amb` program exactly like a shell script or native executable.
Sandboxing, capability restrictions, and untrusted-code isolation are not
provided.

The borrow checker protects checked references, and `baku` gates raw-pointer
operations, but this is not a formal proof of memory safety.

## Hardening already in place

- Borrow-checked references and explicit `baku` blocks for raw pointers.
- Checked size arithmetic before allocations in the runtime.
- Thread-local error state and RNG state; promise state synchronized with a
  mutex.
- A parser nesting limit that returns a diagnostic instead of overflowing the
  stack.
- UTF-8 to UTF-16 conversion for Windows paths and commands.
- No external Rust crates in the compiler.
- Test suites including malformed-input robustness, cross-platform
  cross-compilation, and ASan/UBSan/TSan audits during development.
- Self-contained C output: `emit-c` needs no Ambalang-specific headers.

## Verifying a download

Prebuilt installers are currently **not code-signed or notarized**. Build from
source if you need maximum assurance:

```sh
git clone https://github.com/dextryayers/ambalang
cd ambalang
cargo test --release
cargo build --release
```

Package artifacts are reproducible with `packaging/build-all.sh`; compare
checksums with the release page before installing.

## License

This policy is part of the MIT-licensed Ambalang project.
