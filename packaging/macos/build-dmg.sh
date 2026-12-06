#!/bin/sh
# Gawe installer macOS (.dmg) kanggo ambalang. Mung bisa mlaku ing macOS
# (mbutuhake hdiutil).
#
# Panggunaan:
#   packaging/macos/build-dmg.sh [arsitektur] [binary]
#   conto: packaging/macos/build-dmg.sh arm64 target/aarch64-apple-darwin/release/ambalang

set -eu

VERSION=0.1.26
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
ARCH=${1:-$(uname -m)}
BIN=${2:-$ROOT/target/release/ambalang}

command -v hdiutil >/dev/null 2>&1 || {
    echo "hdiutil ora ditemokake; .dmg mung bisa digawe ing macOS" >&2
    exit 1
}
[ -x "$BIN" ] || { echo "binary ora ditemokake: $BIN" >&2; exit 1; }

STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT

mkdir -p "$STAGE/Ambalang"
install -m 755 "$BIN" "$STAGE/Ambalang/ambalang"
install -m 644 "$ROOT/README.md" "$STAGE/Ambalang/README.md"
install -m 644 "$ROOT/packaging/linux/ambalang.1" "$STAGE/Ambalang/ambalang.1"
ln -s /usr/local/bin "$STAGE/Ambalang/bin"

mkdir -p "$ROOT/dist"
OUT=$ROOT/dist/ambalang-${VERSION}-macos-${ARCH}.dmg
hdiutil create \
    -volname "Ambalang $VERSION" \
    -srcfolder "$STAGE" \
    -ov -format UDZO \
    "$OUT" >/dev/null
echo "$OUT"
