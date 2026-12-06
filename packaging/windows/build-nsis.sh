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

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
VERSION=$("$ROOT/packaging/version.sh")
ARCH=${1:-x86_64}

case "$ARCH" in
    x86_64) TRIPLE=x86_64-pc-windows-gnu ;;
    i686) TRIPLE=i686-pc-windows-gnu ;;
    aarch64) TRIPLE=aarch64-pc-windows-gnullvm ;;
    *) echo "arsitektur ora didhukung: $ARCH (x86_64, i686, aarch64)" >&2; exit 1 ;;
esac
BIN=${2:-$ROOT/target/$TRIPLE/release/ambalang.exe}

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
