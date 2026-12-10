#!/bin/sh
# Pasang ambalang saka image DMG iki.
#
# Panggunaan:
#   sh install.command            Pasang menyang /usr/local (butuh sudo)
#   sh install.command --user     Pasang menyang ~/.local (tanpa sudo)
#   sh install.command <prefix>   Pasang menyang <prefix>/bin

set -eu

HERE=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

case "${1:-}" in
    --user) PREFIX=$HOME/.local ;;
    "") PREFIX=/usr/local ;;
    *) PREFIX=$1 ;;
esac

BIN_DIR=$PREFIX/bin
MAN_DIR=$PREFIX/share/man/man1
SUDO=

# Cek BIN_DIR lan MAN_DIR, bukan mung BIN_DIR. Kanggo direktori sing durung
# ana, tengok parent sing paling cedo ana.
path_writable_or_creatable() {
    check=$1
    while [ ! -e "$check" ] && [ ! -L "$check" ]; do
        parent=$(dirname "$check")
        if [ "$parent" = "$check" ]; then
            break
        fi
        check=$parent
    done
    [ -w "$check" ]
}

if ! path_writable_or_creatable "$BIN_DIR" || ! path_writable_or_creatable "$MAN_DIR"; then
    SUDO=sudo
fi

$SUDO mkdir -p "$BIN_DIR" "$MAN_DIR"
$SUDO install -m 755 "$HERE/ambalang" "$BIN_DIR/ambalang"
$SUDO install -m 644 "$HERE/ambalang.1" "$MAN_DIR/ambalang.1"
# Binary sing diundhuh lumantar DMG bisa nduweni atribut quarantine Gatekeeper.
$SUDO xattr -d com.apple.quarantine "$BIN_DIR/ambalang" 2>/dev/null || true

printf '\nAmbalang kapasang ing %s/ambalang\n' "$BIN_DIR"
printf 'Yen %s durung ana ing PATH, tambahake dhisik.\n' "$BIN_DIR"
printf 'Mbusak: %srm -f %s/ambalang %s/ambalang.1\n' "$SUDO " "$BIN_DIR" "$MAN_DIR"
