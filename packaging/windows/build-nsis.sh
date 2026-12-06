#!/bin/sh
# Gawe installer Windows (.exe) nganggo NSIS saka Linux utawa Windows.
#
# Panggunaan:
#   packaging/windows/build-nsis.sh [arsitektur] [binary]
#   conto: packaging/windows/build-nsis.sh x86_64 \
#              target/x86_64-pc-windows-gnu/release/ambalang.exe
#
# Mbutuhake makensis (Debian/Ubuntu: 'apt install nsis').

set -eu

VERSION=0.1.26
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
ARCH=${1:-x86_64}
BIN=${2:-$ROOT/target/x86_64-pc-windows-gnu/release/ambalang.exe}

[ -f "$BIN" ] || { echo "binary ora ditemokake: $BIN" >&2; exit 1; }
command -v makensis >/dev/null 2>&1 || {
    echo "makensis ora ditemokake; pasang NSIS" >&2
    exit 1
}

mkdir -p "$ROOT/dist"
OUT=$ROOT/dist/ambalang-${VERSION}-windows-${ARCH}-setup.exe
makensis \
    -DVERSION="$VERSION" \
    -DARCH="$ARCH" \
    -DBINARY="$(CDPATH= cd -- "$(dirname -- "$BIN")" && pwd)/$(basename -- "$BIN")" \
    -DOUTFILE="$OUT" \
    -X"SetCompressor /SOLID lzma" \
    "$ROOT/packaging/windows/ambalang.nsi" >/dev/null
echo "$OUT"
