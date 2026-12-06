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
if [ ! -d "$BIN_DIR" ] || [ ! -w "$BIN_DIR" ]; then
    SUDO=sudo
fi

$SUDO mkdir -p "$BIN_DIR" "$MAN_DIR"
$SUDO install -m 755 "$HERE/ambalang" "$BIN_DIR/ambalang"
$SUDO install -m 644 "$HERE/ambalang.1" "$MAN_DIR/ambalang.1"

printf '\nAmbalang kapasang ing %s/ambalang\n' "$BIN_DIR"
printf 'Yen %s durung ana ing PATH, tambahake dhisik.\n' "$BIN_DIR"
printf 'Mbusak: %srm -f %s/ambalang %s/ambalang.1\n' "$SUDO " "$BIN_DIR" "$MAN_DIR"
