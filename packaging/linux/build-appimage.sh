#!/bin/sh
# Gawe AppImage portabel (mlaku ing meh kabeh distro Linux, tanpa root).
#
# Panggunaan:
#   packaging/linux/build-appimage.sh [arsitektur] [binary]
#
# Mbutuhake `appimagetool` ing PATH (utawa download saka
# https://github.com/AppImage/appimagetool/releases).

set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
VERSION=$("$ROOT/packaging/version.sh")
ARCH=${1:-x86_64}
BIN=${2:-$ROOT/target/release/ambalang}

[ -x "$BIN" ] || { echo "binary ora ditemokake: $BIN" >&2; exit 1; }
command -v appimagetool >/dev/null 2>&1 || {
    echo "appimagetool ora ditemokake; download saka https://github.com/AppImage/appimagetool/releases" >&2
    exit 1
}

STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT
APPDIR=$STAGE/Ambalang.AppDir
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/man/man1"

install -m 755 "$BIN" "$APPDIR/usr/bin/ambalang"
install -m 644 "$ROOT/packaging/linux/ambalang.1" "$APPDIR/usr/share/man/man1/ambalang.1"
install -m 644 "$ROOT/public/logo.png" "$APPDIR/ambalang.png" 2>/dev/null || true

cat > "$APPDIR/AppRun" <<'EOF'
#!/bin/sh
HERE=$(dirname "$(readlink -f "$0")")
exec "$HERE/usr/bin/ambalang" "$@"
EOF
chmod +x "$APPDIR/AppRun"

cat > "$APPDIR/ambalang.desktop" <<'EOF'
[Desktop Entry]
Name=Ambalang
Comment=Compiler basa Jawa
Exec=ambalang
Icon=ambalang
Terminal=true
Type=Application
Categories=Development;
EOF

mkdir -p "$ROOT/dist"
OUT=$ROOT/dist/ambalang-${VERSION}-linux-${ARCH}.AppImage
set --
if [ -n "${APPIMAGE_RUNTIME:-}" ]; then
    set -- --runtime-file "$APPIMAGE_RUNTIME"
fi
ARCH="$ARCH" appimagetool "$@" "$APPDIR" "$OUT" >/dev/null
echo "$OUT"
