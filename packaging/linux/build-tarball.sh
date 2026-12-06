#!/bin/sh
# Gawe arsip portabel ambalang-VERSION-OSS-ARCH.tar.gz.
#
# Panggunaan:
#   packaging/linux/build-tarball.sh [oss] [arsitektur] [binary]
#   conto: packaging/linux/build-tarball.sh linux x86_64 target/release/ambalang

set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
VERSION=$("$ROOT/packaging/version.sh")
OSS=${1:-linux}
ARCH=${2:-$(uname -m)}
BIN=${3:-$ROOT/target/release/ambalang}

[ -x "$BIN" ] || { echo "binary ora ditemokake: $BIN" >&2; exit 1; }

NAME=ambalang-$VERSION-$OSS-$ARCH
STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT

mkdir -p "$STAGE/$NAME"
install -m 755 "$BIN" "$STAGE/$NAME/ambalang"
install -m 644 "$ROOT/README.md" "$STAGE/$NAME/README.md"
install -m 644 "$ROOT/packaging/linux/ambalang.1" "$STAGE/$NAME/ambalang.1"

mkdir -p "$ROOT/dist"
tar czf "$ROOT/dist/$NAME.tar.gz" -C "$STAGE" "$NAME"
echo "$ROOT/dist/$NAME.tar.gz"
