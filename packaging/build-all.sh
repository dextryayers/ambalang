#!/bin/sh
# Bangun kabeh installer sing bisa digawe saka binary sing wis ana ing target/.
#
# Prasyarat toolchain didokumentasikake ing packaging/README.md. Binary asing
# dibangun dhisik, contone:
#   cargo build --release
#   cargo build --release --target x86_64-pc-windows-gnu
#   CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER=<zig-wrapper> \
#       cargo build --release --target aarch64-apple-darwin

set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
VERSION=$("$ROOT/packaging/version.sh")
DIST=$ROOT/dist
mkdir -p "$DIST"

built=0
skipped=0

run() {
    echo "› $*"
    "$@"
    built=$((built + 1))
}

skip() {
    echo "- dilewati: $*"
    skipped=$((skipped + 1))
}

have() { command -v "$1" >/dev/null 2>&1; }

linux_set() {
    bin=$1
    arch=$2
    deb=$3
    rpmarch=$4
    if [ ! -x "$bin" ]; then
        skip "Linux $arch ($bin durung dibangun)"
        return
    fi
    run "$ROOT/packaging/linux/build-tarball.sh" linux "$arch" "$bin"
    if have dpkg-deb; then
        run "$ROOT/packaging/linux/build-deb.sh" "$deb" "$bin"
    else
        skip "deb $arch (dpkg-deb ora ana)"
    fi
    if have rpmbuild; then
        run "$ROOT/packaging/linux/build-rpm.sh" "$bin" "$rpmarch"
    else
        skip "rpm $arch (rpmbuild ora ana)"
    fi
}

windows_set() {
    arch=$1
    bin=$2
    if [ ! -f "$bin" ]; then
        skip "Windows $arch ($bin durung dibangun)"
        return
    fi
    if have makensis; then
        run "$ROOT/packaging/windows/build-nsis.sh" "$arch" "$bin"
    else
        skip "Windows $arch .exe (makensis ora ana)"
    fi
    if have wixl; then
        run "$ROOT/packaging/windows/build-wixl.sh" "$arch" "$bin"
    else
        skip "Windows $arch .msi (wixl ora ana)"
    fi
}

macos_set() {
    arch=$1
    bin=$2
    if [ ! -x "$bin" ]; then
        skip "macOS $arch ($bin durung dibangun)"
        return
    fi
    run "$ROOT/packaging/macos/build-dmg.sh" "$arch" "$bin"
    if have pkgbuild; then
        run "$ROOT/packaging/macos/build-pkg.sh" "$arch" "$bin"
    else
        skip "macOS $arch .pkg (pkgbuild mung ana ing macOS)"
    fi
}

linux_set "$ROOT/target/release/ambalang" x86_64 amd64 x86_64
linux_set "$ROOT/target/i686-unknown-linux-gnu/release/ambalang" i686 i386 i686
linux_set "$ROOT/target/aarch64-unknown-linux-gnu/release/ambalang" aarch64 arm64 aarch64

windows_set x86_64 "$ROOT/target/x86_64-pc-windows-gnu/release/ambalang.exe"
windows_set i686 "$ROOT/target/i686-pc-windows-gnu/release/ambalang.exe"
windows_set aarch64 "$ROOT/target/aarch64-pc-windows-gnullvm/release/ambalang.exe"

macos_set arm64 "$ROOT/target/aarch64-apple-darwin/release/ambalang"
macos_set x86_64 "$ROOT/target/x86_64-apple-darwin/release/ambalang"

if have appimagetool; then
    run "$ROOT/packaging/linux/build-appimage.sh" x86_64 "$ROOT/target/release/ambalang"
else
    skip "AppImage (butuh appimagetool lan APPIMAGE_RUNTIME)"
fi

echo
echo "Rampung: $built paket dibangun, $skipped dilewati. Asil ing $DIST"
