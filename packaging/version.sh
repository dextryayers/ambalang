#!/bin/sh
# Cetak versi rilis saka Cargo.toml, sumber tunggal kanggo kabeh paket.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
CARGO_TOML=$ROOT/Cargo.toml

if [ ! -f "$CARGO_TOML" ]; then
    echo "Cargo.toml ora ditemokake ing $ROOT" >&2
    exit 1
fi

VERSION=$(sed -n 's/^version[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' "$CARGO_TOML" | head -n 1)

if [ -z "$VERSION" ]; then
    echo "versi paket kosong utawa ora ditemokake ing $CARGO_TOML" >&2
    exit 1
fi

case "$VERSION" in
    *[!0-9A-Za-z.+_-]* | .* | *. | *..* | *[+-].*)
        echo "versi paket ora valid: $VERSION" >&2
        exit 1
        ;;
esac

printf '%s\n' "$VERSION"
