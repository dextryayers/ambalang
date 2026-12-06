#!/bin/sh
# Cetak versi rilis saka Cargo.toml, sumber tunggal kanggo kabeh paket.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
sed -n 's/^version[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' "$ROOT/Cargo.toml" | head -n 1
