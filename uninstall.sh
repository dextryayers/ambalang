#!/bin/sh
# Busak compiler Ambalang sing dipasang dening install.sh.
#
# Panggunaan:
#   ./uninstall.sh                  Busak saka /usr/bin (nganggo sudo yen perlu)
#   ./uninstall.sh --user           Busak saka ~/.local/bin
#   ./uninstall.sh --bin-dir <dir>  Busak saka direktori tartamtu
#
# Lingkungan:
#   AMBA_BIN_DIR   Direktori asal (padha karo --bin-dir)

set -eu

PROGRAM=ambalang
USER_MODE=0
BIN_DIR=${AMBA_BIN_DIR:-}

usage() {
    cat <<'EOF'
Panggunaan: ./uninstall.sh [opsi]

Opsi:
  --user             Busak saka ~/.local/bin
  --system           Busak saka /usr/bin (gawan)
  --bin-dir <dir>    Busak saka <dir> tartamtu
  -h, --help         Tampilake pandhuan iki

Tanpa opsi, ambalang dibusak saka /usr/bin. Yen direktori kasebut
ora bisa ditulisi, uninstall.sh nggunakake sudo kanthi otomatis.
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

if [ -z "$BIN_DIR" ]; then
    if [ "$USER_MODE" -eq 1 ]; then
        BIN_DIR=${HOME:?HOME ora disetel}/.local/bin
    else
        BIN_DIR=/usr/bin
    fi
fi

TARGET=$BIN_DIR/$PROGRAM
if [ ! -e "$TARGET" ]; then
    info "ora ana $TARGET; ora ana sing dibusak"
    exit 0
fi

SUDO=
if [ ! -w "$BIN_DIR" ]; then
    if command -v sudo >/dev/null 2>&1; then
        SUDO=sudo
    else
        die "$BIN_DIR ora bisa ditulisi; coba 'sudo ./uninstall.sh'"
    fi
fi

$SUDO rm -f "$TARGET"
if [ -e "$TARGET" ]; then
    die "gagal mbusak $TARGET"
fi
ok "✓ $PROGRAM dibusak saka $TARGET"

# Yen isih ana ambalang liya ing PATH, kandhani pangguna supaya ora bingung.
if command -v "$PROGRAM" >/dev/null 2>&1; then
    info "isih ana $PROGRAM liya ing PATH: $(command -v "$PROGRAM")"
fi
