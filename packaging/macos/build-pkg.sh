#!/bin/sh
# Gawe installer macOS (.pkg) kanggo ambalang. Mung bisa mlaku ing macOS
# (mbutuhake pkgbuild).
#
# Panggunaan:
#   packaging/macos/build-pkg.sh [arsitektur] [binary]

set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
VERSION=$("$ROOT/packaging/version.sh")
ARCH=${1:-$(uname -m)}
BIN=${2:-$ROOT/target/release/ambalang}

command -v pkgbuild >/dev/null 2>&1 || {
    echo "pkgbuild ora ditemokake; .pkg mung bisa digawe ing macOS" >&2
    exit 1
}
[ -x "$BIN" ] || { echo "binary ora ditemokake: $BIN" >&2; exit 1; }

STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT

mkdir -p "$STAGE/usr/local/bin" "$STAGE/usr/local/share/man/man1"
install -m 755 "$BIN" "$STAGE/usr/local/bin/ambalang"
install -m 644 "$ROOT/packaging/linux/ambalang.1" "$STAGE/usr/local/share/man/man1/ambalang.1"

mkdir -p "$ROOT/dist"
OUT=$ROOT/dist/ambalang-${VERSION}-macos-${ARCH}.pkg
pkgbuild \
    --root "$STAGE" \
    --identifier dev.ambalang.cli \
    --version "$VERSION" \
    --install-location / \
    "$OUT" >/dev/null
echo "$OUT"
