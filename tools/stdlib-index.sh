#!/bin/sh
# Gawe (utawa mriksa) katalog standard library saka isi std/.
#
# Panggunaan:
#   tools/stdlib-index.sh          Tulis maneh std/KATALOG.md
#   tools/stdlib-index.sh --check  Gagal yen KATALOG.md ora anyar

set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
OUT=$ROOT/std/KATALOG.md
CHECK=0
if [ "${1:-}" = "--check" ]; then
    CHECK=1
fi

TMP=$(mktemp)
trap 'rm -f "$TMP"' EXIT

{
    echo "# Katalog Standard Library"
    echo
    echo "> Digawe otomatis dening \`tools/stdlib-index.sh\`; aja diowahi manual."
    echo
    find "$ROOT/std" -name '*.amb' | sort | while IFS= read -r f; do
        rel=${f#"$ROOT/std/"}
        pkg=$(sed -n 's/^paket[[:space:]][[:space:]]*\([^;]*\);.*/\1/p' "$f" | head -n 1)
        desc=$(sed -n 's/^\/\/[[:space:]]*//p' "$f" | head -n 1)
        printf -- '- `%s`' "$rel"
        if [ -n "$pkg" ]; then
            printf ' - paket `%s`' "$pkg"
        fi
        if [ -n "$desc" ]; then
            printf ': %s' "$desc"
        fi
        printf '\n'
    done
    printf '\nTotal: %s modul\n' "$(find "$ROOT/std" -name '*.amb' | wc -l | tr -d ' ')"
} > "$TMP"

if [ "$CHECK" -eq 1 ]; then
    if ! cmp -s "$TMP" "$OUT"; then
        echo "std/KATALOG.md ora anyar; jalankan tools/stdlib-index.sh" >&2
        exit 1
    fi
    echo "std/KATALOG.md anyar"
else
    mv "$TMP" "$OUT"
    echo "$OUT"
fi
