#!/bin/sh
# Gawe paket RPM kanggo ambalang (mbutuhake rpmbuild).
#
# Panggunaan:
#   packaging/linux/build-rpm.sh [binary] [arsitektur-rpm]
#   conto: packaging/linux/build-rpm.sh target/aarch64-unknown-linux-gnu/release/ambalang aarch64

set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
VERSION=$("$ROOT/packaging/version.sh")
BIN=${1:-$ROOT/target/release/ambalang}
RPM_ARCH=${2:-}

[ -x "$BIN" ] || { echo "binary ora ditemokake: $BIN" >&2; exit 1; }
command -v rpmbuild >/dev/null 2>&1 || {
    echo "rpmbuild ora ditemokake; pasang paket 'rpm-build' (Fedora) utawa 'rpm' (Debian/Ubuntu)" >&2
    exit 1
}

TOPDIR=$ROOT/dist/rpmbuild
rm -rf "$TOPDIR"
mkdir -p "$TOPDIR/SOURCES" "$TOPDIR/SPECS"

STAGE=$TOPDIR/SOURCES/ambalang-$VERSION
mkdir -p "$STAGE"
install -m 755 "$BIN" "$STAGE/ambalang"
install -m 644 "$ROOT/packaging/linux/ambalang.1" "$STAGE/ambalang.1"
tar czf "$TOPDIR/SOURCES/ambalang-$VERSION.tar.gz" -C "$TOPDIR/SOURCES" "ambalang-$VERSION"
rm -rf "$STAGE"

sed "s/^Version:.*/Version:        $VERSION/" \
    "$ROOT/packaging/linux/ambalang.spec" > "$TOPDIR/SPECS/ambalang.spec"
set --
if [ -n "$RPM_ARCH" ]; then
    set -- --target "$RPM_ARCH"
fi
rpmbuild -bb "$@" \
    --define "_topdir $TOPDIR" \
    --define "_sourcedir $TOPDIR/SOURCES" \
    --define "__strip /bin/true" \
    "$TOPDIR/SPECS/ambalang.spec" >/dev/null

find "$TOPDIR/RPMS" -name '*.rpm' -exec sh -c 'mkdir -p "$0/dist" && cp "$1" "$0/dist/" && echo "$0/dist/$(basename "$1")"' "$ROOT" {} \;
rm -rf "$TOPDIR"
