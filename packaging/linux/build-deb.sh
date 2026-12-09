#!/bin/sh
# Gawe paket Debian/Ubuntu (.deb) kanggo ambalang.
#
# Panggunaan:
#   packaging/linux/build-deb.sh [arsitektur] [binary]
#
# Arsitektur Debian: amd64 (gawan), arm64, i386, armhf.
# Binary gawan: target/release/ambalang (utawa target/<triple>/release/ambalang).

set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
VERSION=$("$ROOT/packaging/version.sh")

ARCH=${1:-amd64}
BIN=${2:-$ROOT/target/release/ambalang}

case "$ARCH" in
    amd64 | arm64 | i386 | armhf) ;;
    *) echo "arsitektur ora didhukung: $ARCH (nggunakake amd64, arm64, i386, utawa armhf)" >&2; exit 1 ;;
esac

[ -x "$BIN" ] || { echo "binary ora ditemokake: $BIN" >&2; exit 1; }
command -v dpkg-deb >/dev/null 2>&1 || { echo "dpkg-deb ora ditemokake" >&2; exit 1; }

STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT

mkdir -p "$STAGE/DEBIAN" \
    "$STAGE/usr/bin" \
    "$STAGE/usr/share/man/man1" \
    "$STAGE/usr/share/doc/ambalang"

install -m 755 "$BIN" "$STAGE/usr/bin/ambalang"
install -m 644 "$ROOT/packaging/linux/ambalang.1" "$STAGE/usr/share/man/man1/ambalang.1"
gzip -9n "$STAGE/usr/share/man/man1/ambalang.1"
install -m 644 "$ROOT/README.md" "$STAGE/usr/share/doc/ambalang/README.md"

SIZE=$(du -sk "$STAGE" | cut -f1)

# `mktemp` mode 0700 ora kudu diturunake menyang direktori paket. File
# nyebelas lan izin eksekusi binary sing wis dipasang `install` ora diowahi.
find "$STAGE" -type d -exec chmod 755 {} +

cat > "$STAGE/DEBIAN/control" <<EOF
Package: ambalang
Version: $VERSION-1
Section: devel
Priority: optional
Architecture: $ARCH
Installed-Size: $SIZE
Depends: libc6
Recommends: gcc, python3
Suggests: clang
Maintainer: Ambalang Developers <ytaniipid@gmail.com>
Description: compiler basa Jawa kanthi backend C lan WGSL
 Ambalang is a Javanesque programming language with static type
 inference, borrow-checked memory safety, and C and WGSL backends.
 The compiler lowers programs to self-contained C and compiles them
 with the system C compiler.
EOF

mkdir -p "$ROOT/dist"
OUT=$ROOT/dist/ambalang_${VERSION}-1_${ARCH}.deb
dpkg-deb --build --root-owner-group "$STAGE" "$OUT" >/dev/null
echo "$OUT"
