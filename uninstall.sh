#!/bin/sh
# Busak compiler Ambalang sing dipasang dening install.sh.
#
# Panggunaan:
#   ./uninstall.sh                  Busak saka lokasi standar OS
#   ./uninstall.sh --user           Busak saka ~/.local/bin
#   ./uninstall.sh --system         Busak saka lokasi sistem
#   ./uninstall.sh --bin-dir <dir>  Busak saka direktori tartamtu
#
# Lingkungan:
#   AMBA_BIN_DIR   Direktori asal (padha karo --bin-dir)

set -eu

USER_MODE=0
BIN_DIR=${AMBA_BIN_DIR:-}

deteksi_os() {
    case "$(uname -s 2>/dev/null || echo unknown)" in
        Linux*) echo linux ;;
        Darwin*) echo macos ;;
        MINGW* | MSYS* | CYGWIN*) echo windows ;;
        *) echo unknown ;;
    esac
}

OS=$(deteksi_os)
PROGRAM=ambalang
if [ "$OS" = windows ]; then
    PROGRAM=ambalang.exe
fi

usage() {
    cat <<EOF
Panggunaan: ./uninstall.sh [opsi]

OS sing dideteksi: $OS

Opsi:
  --user             Busak saka ~/.local/bin
  --system           Busak saka lokasi sistem OS
  --bin-dir <dir>    Busak saka <dir> tartamtu
  -h, --help         Tampilake pandhuan iki

Lokasi standar:
  Linux   : /usr/bin
  macOS   : /usr/local/bin
  Windows : %LOCALAPPDATA%/Programs/Ambalang/bin

Yen direktori ora bisa ditulisi, uninstall.sh nggunakake sudo ing Linux/macOS.
EOF
}

supports_color() {
    [ -t 1 ] && [ -z "${NO_COLOR:-}" ] && [ "${TERM:-}" != "dumb" ]
}

say() {
    if supports_color; then
        printf '\033[%sm%s\033[0m\n' "$1" "$2"
    else
        printf '%s\n' "$2"
    fi
}

info() { say '36' "$1"; }
ok() { say '32' "$1"; }
die() {
    say '1;31' "error: $1" >&2
    exit 1
}

while [ $# -gt 0 ]; do
    case "$1" in
        --system) USER_MODE=0 ;;
        --user) USER_MODE=1 ;;
        --bin-dir)
            [ $# -ge 2 ] || die "--bin-dir mbutuhake direktori"
            BIN_DIR=$2
            shift
            ;;
        -h | --help)
            usage
            exit 0
            ;;
        *) die "opsi ora dingerteni: $1 (coba --help)" ;;
    esac
    shift
done

win_appdata() {
    if [ -n "${LOCALAPPDATA:-}" ]; then
        if command -v cygpath >/dev/null 2>&1; then
            cygpath -u "$LOCALAPPDATA"
        else
            printf '%s' "$LOCALAPPDATA"
        fi
    else
        printf '%s/AppData/Local' "$HOME"
    fi
}

if [ -z "$BIN_DIR" ]; then
    if [ "$USER_MODE" -eq 1 ]; then
        BIN_DIR=${HOME:?HOME ora disetel}/.local/bin
    else
        case "$OS" in
            linux) BIN_DIR=/usr/bin ;;
            macos) BIN_DIR=/usr/local/bin ;;
            windows) BIN_DIR="$(win_appdata)/Programs/Ambalang/bin" ;;
            *) BIN_DIR=/usr/local/bin ;;
        esac
    fi
fi

TARGET=$BIN_DIR/$PROGRAM
# `-e` ora kenal symlink rusak; `-L` kudu dicek kapisah supaya ora ana
# entri PATH sing nyangkut.
if [ ! -e "$TARGET" ] && [ ! -L "$TARGET" ]; then
    info "ora ana $TARGET; ora ana sing dibusak"
    exit 0
fi

SUDO=
if [ ! -w "$BIN_DIR" ]; then
    if [ "$OS" != windows ] && command -v sudo >/dev/null 2>&1; then
        SUDO=sudo
    else
        die "$BIN_DIR ora bisa ditulisi; gunakake --user utawa --bin-dir"
    fi
fi

$SUDO rm -f "$TARGET"
if [ -e "$TARGET" ] || [ -L "$TARGET" ]; then
    die "gagal mbusak $TARGET"
fi
ok "✓ $PROGRAM dibusak saka $TARGET"

# Yen isih ana ambalang liya ing PATH, kandhani pangguna supaya ora bingung.
if command -v "$PROGRAM" >/dev/null 2>&1; then
    info "isih ana $PROGRAM liya ing PATH: $(command -v "$PROGRAM")"
fi
