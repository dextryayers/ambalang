#!/bin/sh
# Jalankan kabeh benchmark Ambalang. Angka gumantung mesin; gunakake kanggo
# mbandhingake owah-owahan ing mesin sing padha.
#
# Panggunaan:
#   bench/run.sh [binary-ambalang]

set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
BIN=${1:-$ROOT/target/release/ambalang}

[ -x "$BIN" ] || { echo "binary ora ditemokake: $BIN (cargo build --release dhisik)" >&2; exit 1; }

for f in "$ROOT"/bench/*.amb; do
    printf '%-12s ' "$(basename "$f")"
    "$BIN" run "$f"
done
