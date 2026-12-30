#!/usr/bin/env bash
# Swift package gate: generated files, build with warnings as errors, tests, example and page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
fail() { printf 'Swift: %s\n' "$1" >&2; exit 1; }

python3 -I tools/gen_swift.py --check
cargo build --release --offline --locked -p ricemath-frame-capi
lib="$PWD/target/release"
[ -f "$lib/libricemath_frame_capi.so" ] || fail "target/release/libricemath_frame_capi.so is missing"
[ -f "$lib/libricemath_frame_capi.a" ] || fail "target/release/libricemath_frame_capi.a is missing"
mkdir -p target/swift

# The replay data: the same command as the Java step of java/run_tests.sh, output in target/swift/.
cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include java/src/test/c/reference.c \
  "$lib/libricemath_frame_capi.a" -ldl -lpthread -lm -o target/swift/reference
target/swift/reference > target/swift/reference.tsv
[ -s target/swift/reference.tsv ] || fail "the replay data is empty"

flags=(--package-path swift --scratch-path "$PWD/target/swift"
  -Xlinker -L"$lib" -Xlinker -rpath -Xlinker "$lib" -Xswiftc -warnings-as-errors)
RICEMATH_SWIFT_REPLAY="$PWD/target/swift/reference.tsv" swift test "${flags[@]}" 2>&1 | tee target/swift/test.log
grep -q 'warning:' target/swift/test.log && fail "the build printed a warning"
grep -qi 'skipped' target/swift/test.log && fail "a test was skipped"
count=$(sed -n 's/^.*Executed \([0-9][0-9]*\) tests\{0,1\}, with 0 failures.*$/\1/p' target/swift/test.log | tail -1)
[ -n "$count" ] && [ "$count" -gt 0 ] || fail "no XCTest test was executed"

swift build --product RiceMathFrameExample "${flags[@]:2}" --package-path swift 2>&1 | tail -3
python3 -I - <<'PY'
import re
import subprocess
import sys
from pathlib import Path

page = Path("swift/README.md").read_text(encoding="utf-8")
section = page.split("## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```swift\n(.*?)```", section, re.S)
want = re.search(r"Output:\n\n```text\n(.*?)```", section, re.S)
if not code or not want:
    sys.exit("Swift: the page has no example or no output")
source = Path("swift/Sources/RiceMathFrameExample/main.swift").read_text(encoding="utf-8")
if code.group(1) != source:
    sys.exit("Swift: the example of the page differs from RiceMathFrameExample/main.swift")
run = subprocess.run(["target/swift/debug/RiceMathFrameExample"], capture_output=True, text=True, check=False)
if run.returncode != 0 or run.stdout != want.group(1):
    sys.exit("Swift: the output of the example differs from the page:\n" + run.stdout + run.stderr)
print("Swift: example and page agree")
PY
echo "Swift: $count XCTest tests passed"
