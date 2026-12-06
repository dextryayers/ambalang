#!/bin/sh
# Mriksa yen saben modul std/ bisa diimpor lan lolos front end + C check.
#
# Panggunaan:
#   tools/stdlib-check.sh [binary-ambalang]

set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
BIN=${1:-$ROOT/target/release/ambalang}

[ -x "$BIN" ] || { echo "binary ora ditemokake: $BIN (cargo build --release dhisik)" >&2; exit 1; }

KERJA=$(mktemp -d)
trap 'rm -rf "$KERJA"' EXIT
find "$ROOT/std" -name '*.amb' | sort > "$KERJA/daftar"

lulus=0
gagal=0
while IFS= read -r f; do
    rel=${f#"$ROOT/std/"}
    printf 'gawe "std/%s" minangka m;\n' "$rel" > "$KERJA/program.amb"
    if "$BIN" check "$KERJA/program.amb" >/dev/null 2>"$KERJA/err"; then
        lulus=$((lulus + 1))
    else
        gagal=$((gagal + 1))
        echo "GAGAL: std/$rel" >&2
        head -n 3 "$KERJA/err" >&2
    fi
done < "$KERJA/daftar"

echo "$lulus lulus, $gagal gagal"
[ "$gagal" -eq 0 ]
