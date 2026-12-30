#!/usr/bin/env bash
# Check the PHP package. Run from any directory. A missing php is the only skip.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP is older than 8.2" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "PHP extension ffi is not loaded" >&2; exit 1; }

python3 -I tools/gen_php.py --check
cargo build --release --offline --locked -p ricemath-frame-capi

mkdir -p target/php
cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include \
    java/src/test/c/reference.c target/release/libricemath_frame_capi.a \
    -ldl -lpthread -lm -o target/php/reference
target/php/reference > target/php/reference.tsv

while IFS= read -r file; do
    php -l "$file"
done < <(find php -name '*.php' -type f | sort)

export RICEMATH_FRAME_LIB="$PWD/target/release/libricemath_frame_capi.so"
export RICEMATH_FRAME_HOME="$PWD/php"

run_php() {
    local out="$1"
    local err="$2"
    shift 2
    set +e
    php -d ffi.enable=1 -d error_reporting=E_ALL -d display_errors=stderr -d log_errors=0 \
        "$@" >"$out" 2>"$err"
    local status=$?
    set -e
    if [[ $status -ne 0 ]]; then
        echo "PHP failed ($status): $*" >&2
        cat "$err" >&2
        cat "$out" >&2
        exit 1
    fi
    if [[ -s "$err" ]]; then
        echo "PHP wrote a diagnostic: $*" >&2
        cat "$err" >&2
        exit 1
    fi
}

run_php target/php/coverage.out target/php/coverage.err php/tests/coverage.php
run_php target/php/replay.out target/php/replay.err php/tests/replay.php target/php/reference.tsv
run_php target/php/errors.out target/php/errors.err php/tests/errors.php
run_php target/php/loader.out target/php/loader.err php/tests/loader.php
run_php target/php/page.out target/php/page.err php/tests/page.php
RICEMATH_FRAME_LIB="$PWD/no-such-libricemath_frame_capi.so" \
    run_php target/php/loader-missing.out target/php/loader-missing.err php/tests/loader.php missing
cat target/php/coverage.out target/php/replay.out target/php/errors.out target/php/loader.out \
    target/php/loader-missing.out target/php/page.out

python3 -I - <<'PY'
import re
from pathlib import Path
text = Path("php/README.md").read_text()
part = text.split("## Example", 1)
if len(part) != 2:
    raise SystemExit("the PHP page has no Example section")
code = re.search(r"```php\n(.*?)```", part[1], re.S)
out = re.search(r"```text\n(.*?)```", part[1], re.S)
if code is None or out is None:
    raise SystemExit("the PHP page example has no php fence or no text fence")
Path("target/php/example.php").write_text(code.group(1))
expect = out.group(1)
if not expect.endswith("\n"):
    expect += "\n"
Path("target/php/example.want").write_text(expect)
PY
php -l target/php/example.php
run_php target/php/example.got target/php/example.err target/php/example.php
if ! cmp -s target/php/example.got target/php/example.want; then
    echo "the page example output differs" >&2
    diff -u target/php/example.want target/php/example.got >&2 || true
    exit 1
fi
echo "PHP example matches the page"
