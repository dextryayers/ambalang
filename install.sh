#!/bin/sh
# Pasang compiler Ambalang supaya printah `ambalang` kasedhiya ing CLI.
#
# Panggunaan:
#   ./install.sh                    Pasang menyang lokasi standar OS
#   ./install.sh --user             Pasang kanggo pangguna saiki (~/.local/bin)
#   ./install.sh --system           Pasang menyang lokasi sistem
#   ./install.sh --bin-dir <dir>     Pasang menyang direktori tartamtu
#
# Lokasi standar:
#   Linux   : /usr/bin
#   macOS   : /usr/local/bin
#   Windows : %LOCALAPPDATA%/Programs/Ambalang/bin (liwat Git Bash/MSYS)
#
# Lingkungan:
#   AMBA_BIN_DIR   Direktori tujuan (padha karo --bin-dir)
#   CC             Compiler C sing dipakai runtime
#
# Mbutuhake Rust toolchain (cargo) lan compiler C (cc/gcc/clang).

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
Panggunaan: ./install.sh [opsi]

OS sing dideteksi: $OS

Opsi:
  --user             Pasang kanggo pangguna saiki (~/.local/bin)
  --system           Pasang menyang lokasi sistem OS
  --bin-dir <dir>    Pasang menyang <dir> tartamtu
  -h, --help         Tampilake pandhuan iki

Lokasi standar:
  Linux   : /usr/bin
  macOS   : /usr/local/bin
  Windows : %LOCALAPPDATA%/Programs/Ambalang/bin

Yen direktori ora bisa ditulisi, install.sh nggunakake sudo ing Linux/macOS.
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
warn() { say '33' "peringatan: $1"; }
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

SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
[ -f "$SCRIPT_DIR/Cargo.toml" ] || die "Cargo.toml ora ditemokake ing $SCRIPT_DIR"

command -v cargo >/dev/null 2>&1 ||
    die "cargo ora ditemokake; pasang Rust toolchain dhisik (https://rustup.rs)"

CC_BIN=${CC:-}
if [ -z "$CC_BIN" ]; then
    if [ "$OS" = windows ]; then
        CC_BIN=gcc
    else
        CC_BIN=cc
    fi
fi
command -v "$CC_BIN" >/dev/null 2>&1 ||
    warn "compiler C '$CC_BIN' ora ditemokake; 'ambalang run' lan 'build' butuh iku"

info "› nyusun ambalang (release) kanggo $OS"
BUILD_LOG=$(mktemp 2>/dev/null || echo "${TMPDIR:-/tmp}/ambalang-build.$$")
trap 'rm -f "$BUILD_LOG"' EXIT
if ! (cd "$SCRIPT_DIR" && cargo build --release --quiet) >"$BUILD_LOG" 2>&1; then
    cat "$BUILD_LOG" >&2
    die "cargo build gagal"
fi
rm -f "$BUILD_LOG"
BINARY=$SCRIPT_DIR/target/release/$PROGRAM
[ -x "$BINARY" ] || die "binary release ora ditemokake: $BINARY"

SUDO=
if ! mkdir -p "$BIN_DIR" 2>/dev/null; then
    if [ "$OS" != windows ] && command -v sudo >/dev/null 2>&1; then
        SUDO=sudo
        $SUDO mkdir -p "$BIN_DIR"
    else
        die "ora bisa nggawe direktori $BIN_DIR; gunakake --user utawa --bin-dir"
    fi
fi

if [ ! -w "$BIN_DIR" ]; then
    if [ "$OS" != windows ] && command -v sudo >/dev/null 2>&1; then
        SUDO=sudo
    else
        die "$BIN_DIR ora bisa ditulisi; gunakake --user utawa --bin-dir"
    fi
fi

TMP=$BIN_DIR/.$PROGRAM.$$
$SUDO cp "$BINARY" "$TMP"
$SUDO chmod 755 "$TMP"
$SUDO mv -f "$TMP" "$BIN_DIR/$PROGRAM"

case ":${PATH:-}:" in
    *":$BIN_DIR:"*) ;;
    *)
        warn "$BIN_DIR ora ana ing PATH"
        if [ "$OS" = windows ]; then
            printf '  tambahake liwat System Properties, utawa:\n'
            printf '    setx PATH "%%PATH%%;%s"\n' "$BIN_DIR"
        else
            printf '  tambahake menyang ~/.profile utawa ~/.zshrc:\n'
            printf '    export PATH="%s:$PATH"\n' "$BIN_DIR"
        fi
        ;;
esac

if "$BIN_DIR/$PROGRAM" version >/dev/null 2>&1; then
    VERSION=$("$BIN_DIR/$PROGRAM" version | head -n 1)
    ok "✓ $VERSION kapasang ing $BIN_DIR/$PROGRAM"
else
    warn "binary kapasang nanging ora bisa dijalankan: $BIN_DIR/$PROGRAM"
fi
info "  mbusak: $SCRIPT_DIR/uninstall.sh"
