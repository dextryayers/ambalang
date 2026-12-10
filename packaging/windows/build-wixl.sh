#!/bin/sh
# Gawe installer Windows (.msi) nganggo wixl (msitools) saka Linux/macOS.
#
# Panggunaan:
#   packaging/windows/build-wixl.sh [arsitektur] [binary]
#   conto: packaging/windows/build-wixl.sh x86_64 \
#              target/x86_64-pc-windows-gnu/release/ambalang.exe
#
# Mbutuhake wixl (Debian/Ubuntu: 'apt install msitools').

set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
VERSION=$("$ROOT/packaging/version.sh")
ARCH=${1:-x86_64}

case "$ARCH" in
    x86_64)
        TRIPLE=x86_64-pc-windows-gnu
        PLATFORM=x64
        WIN64=yes
        PROGRAM_FILES=ProgramFiles64Folder
        COMPONENT_GUID=C4E9A2D3-56F8-4B1C-9D7E-2A3B4C5D6E71
        ;;
    i686)
        TRIPLE=i686-pc-windows-gnu
        PLATFORM=x86
        WIN64=no
        PROGRAM_FILES=ProgramFilesFolder
        COMPONENT_GUID=D5F0B3E4-67A9-4C2D-8E8F-3B4C5D6E7F82
        ;;
    aarch64)
        TRIPLE=aarch64-pc-windows-gnullvm
        PLATFORM=arm64
        WIN64=yes
        PROGRAM_FILES=ProgramFiles64Folder
        COMPONENT_GUID=E601C4F5-78BA-4D3E-9F90-4C5D6E7F8093
        ;;
    *)
        echo "arsitektur ora didhukung: $ARCH (x86_64, i686, aarch64)" >&2
        exit 1
        ;;
esac

BIN=${2:-$ROOT/target/$TRIPLE/release/ambalang.exe}
[ -f "$BIN" ] || { echo "binary ora ditemokake: $BIN" >&2; exit 1; }
command -v wixl >/dev/null 2>&1 || {
    echo "wixl ora ditemokake; pasang msitools" >&2
    exit 1
}

mkdir -p "$ROOT/dist"
OUT=$ROOT/dist/ambalang-${VERSION}-windows-${ARCH}.msi
wixl \
    -a "$PLATFORM" \
    -D AppVersion="$VERSION" \
    -D BinaryPath="$(CDPATH= cd -- "$(dirname -- "$BIN")" && pwd)/$(basename -- "$BIN")" \
    -D Platform="$PLATFORM" \
    -D Win64="$WIN64" \
    -D ProgramFilesFolder="$PROGRAM_FILES" \
    -D ComponentGuid="$COMPONENT_GUID" \
    -o "$OUT" \
    "$ROOT/packaging/windows/ambalang.wxs"
echo "$OUT"
