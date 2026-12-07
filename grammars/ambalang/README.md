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
- Language configuration: comments, brackets, auto-closing and surrounding
  pairs, and indentation rules.

## Install

Search for **Ambalang** in the VS Code Extensions view, or install the VSIX:

```sh
code --install-extension ambalang-0.1.0.vsix
```

Then open any `.amb` or `.sirah` file.

## Development

Open this folder in VS Code and press `F5` to launch the Extension Development
Host. To package a VSIX:

```sh
npx @vscode/vsce package --allow-missing-repository
```

## License

MIT.
