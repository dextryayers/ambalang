# Ambalang

Syntax highlighting and editor configuration for the
[Ambalang](https://github.com/dextryayers/ambalang) programming language.

## Features

- Full TextMate grammar for `.amb` and `.sirah` files.
- Distinct colors for declarations, classes, enums, aliases, namespaces,
  labels, enum variants, function and method calls.
- Strings with `${...}` interpolation and every escape sequence.
- Decimal, hexadecimal, binary, and floating-point numbers.
- Every keyword group, every built-in function group, primitive types,
  operators, and bracket punctuation.
- Context-aware completion for keywords, snippets, built-in functions,
  types, document symbols, module aliases, and class members. Member
  completion follows the receiver type, `iki`, `turunan`, and inheritance.
- Completion inside `${...}` interpolation, with suggestions suppressed in
  ordinary strings and comments.
- Hover documentation for keywords, syntax catalog entries, built-in
  functions, and built-in types.
- Signature help for document functions and methods, including parameter
  types, defaults, variadics, and the active argument.
- Document outline for classes, members, enums, type aliases, functions, and
  top-level variables.
- Folding ranges for brace blocks, block comments, and line comment runs.
- Go-to-definition, reference highlighting, import document links, and conservative symbol rename.
- Optional format-on-save through `ambalang.format.onSave`.
- Compiler-backed diagnostics for invalid syntax, types, and borrow errors.
  Errors are mapped back to the original file, including unsaved buffers and
  imported modules.
- Quick fixes for missing braces/comments, similar symbol names, and duplicate
  declarations.
- Document formatting through `ambalang fmt`.
- Source-level debugging through DAP: breakpoints, step/continue, local
  variables, and variable evaluation on the instrumented `--debug` runtime.
- Language configuration: comments, brackets, auto-closing and surrounding
  pairs, and indentation rules.

## Requirements

Diagnostics run the Ambalang compiler. Put `ambalang` on `PATH` or set
`ambalang.compilerPath` to the compiler executable.

## Install

Search for **Ambalang** in the VS Code Extensions view, or install the VSIX:

```sh
code --install-extension ambalang-javanese-0.1.27.vsix
```

Then open any `.amb` or `.sirah` file.

## Commands and settings

- `Ambalang: Check Document` checks the active document immediately.
- `Ambalang: Clear Diagnostics` clears published diagnostics.
- `ambalang.compilerPath` (default `ambalang`) is the compiler command or path.
- `ambalang.diagnostics.enabled` turns compiler diagnostics on or off.
- `ambalang.diagnostics.onType` checks while typing instead of only on save.

## Development

Open this folder in VS Code and press `F5` to launch the Extension Development
Host. Run the extension tests with:

```sh
node --test test
```

To package a VSIX:

```sh
npx @vscode/vsce package --allow-missing-repository
```

## License

MIT.
