#!/bin/sh
# Gawe installer macOS (.dmg) kanggo ambalang.
#
# Ing macOS nggunakake hdiutil. Ing Linux bisa uga:
#   - minangka root: image HFS+ asli (mkfs.hfsplus + mount -o loop),
#   - tanpa root: ISO9660/HFS hybrid (genisoimage),
# banjur trailer UDIF ditambahake dening udif.py.
#
# Panggunaan:
#   packaging/macos/build-dmg.sh [arsitektur] [binary]
#   conto: packaging/macos/build-dmg.sh arm64 target/aarch64-apple-darwin/release/ambalang

set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
VERSION=$("$ROOT/packaging/version.sh")
ARCH=${1:-$(uname -m)}
BIN=${2:-}

if [ -z "$BIN" ]; then
    case "$ARCH" in
        arm64 | aarch64) BIN=$ROOT/target/aarch64-apple-darwin/release/ambalang ;;
        x86_64 | amd64) BIN=$ROOT/target/x86_64-apple-darwin/release/ambalang ;;
        *) BIN=$ROOT/target/release/ambalang ;;
    esac
fi

[ -x "$BIN" ] || { echo "binary ora ditemokake: $BIN" >&2; exit 1; }

STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE" "$STAGE.iso" "$STAGE.hfs.img" "$STAGE.mnt"' EXIT

mkdir -p "$STAGE/Ambalang"
install -m 755 "$BIN" "$STAGE/Ambalang/ambalang"
install -m 644 "$ROOT/README.md" "$STAGE/Ambalang/README.md"
install -m 644 "$ROOT/packaging/linux/ambalang.1" "$STAGE/Ambalang/ambalang.1"
install -m 755 "$ROOT/packaging/macos/install.command" "$STAGE/Ambalang/Pasang.command"

mkdir -p "$ROOT/dist"
OUT=$ROOT/dist/ambalang-${VERSION}-macos-${ARCH}.dmg

if command -v hdiutil >/dev/null 2>&1; then
    hdiutil create \
        -volname "Ambalang $VERSION" \
        -srcfolder "$STAGE" \
        -ov -format UDZO \
        "$OUT" >/dev/null
    echo "$OUT"
    exit 0
fi

command -v python3 >/dev/null 2>&1 || {
    echo "butuh python3 kanggo trailer UDIF" >&2
    exit 1
}

iso_dmg() {
    if command -v genisoimage >/dev/null 2>&1; then
        ISO=genisoimage
    elif command -v mkisofs >/dev/null 2>&1; then
        ISO=mkisofs
    else
        echo "butuh genisoimage/mkisofs kanggo nggawe .dmg tanpa hdiutil" >&2
        exit 1
    fi
    RAW=$STAGE.iso
    "$ISO" -quiet -hfs -hfs-volid "Ambalang $VERSION" -R -J -o "$RAW" "$STAGE"
    python3 "$ROOT/packaging/macos/udif.py" "$RAW" "$OUT" >/dev/null
}

if command -v mkfs.hfsplus >/dev/null 2>&1 && [ "$(id -u)" -eq 0 ] && command -v mount >/dev/null 2>&1; then
    IMG=$STAGE.hfs.img
    MNT=$STAGE.mnt
    SIZE=$(du -sk "$STAGE" | cut -f1)
    SIZE=$((SIZE + SIZE / 4 + 8192))
    dd if=/dev/zero of="$IMG" bs=1024 count="$SIZE" status=none
    mkfs.hfsplus -v "Ambalang $VERSION" "$IMG" >/dev/null 2>&1 || mkfs.hfsplus "$IMG" >/dev/null
    mkdir -p "$MNT"
    if mount -o loop "$IMG" "$MNT" 2>/dev/null; then
        cp -R "$STAGE"/Ambalang "$MNT"/
        sync
        umount "$MNT"
        python3 "$ROOT/packaging/macos/udif.py" "$IMG" "$OUT" >/dev/null
    else
        rmdir "$MNT" 2>/dev/null || true
        rm -f "$IMG"
        iso_dmg
    fi
else
    iso_dmg
fi

python3 "$ROOT/packaging/macos/udif.py" --verify "$OUT"
echo "$OUT"
