#!/usr/bin/env bash
# Visual Basic gate: build the C library, build and run the tests and the page example.
set -euo pipefail
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
cd "$(dirname "${BASH_SOURCE[0]}")/.."
root="$PWD"
cargo build --release --offline --locked -p ricemath-frame-capi
case "$(uname -s)" in
    Darwin) lib="$root/target/release/libricemath_frame_capi.dylib" ;;
    MINGW*|MSYS*|CYGWIN*) lib="$root/target/release/ricemath_frame_capi.dll" ;;
    *) lib="$root/target/release/libricemath_frame_capi.so" ;;
esac
test -f "$lib"
mkdir -p target/vb
rm -rf target/vb/nosrc
mkdir -p target/vb/nosrc
# The replay data is the checked data of the C# step: tests/fixtures and tests/data. No command writes it.
test -f tests/fixtures/values.tsv
test -f tests/fixtures/values_f32.tsv
test -f tests/data/uncertain_reference.tsv
for project in vb/tests/RiceMath.Frame.Vb.Tests.vbproj vb/example/Example.vbproj; do
    dotnet restore "$project" -p:RestoreSources="$root/target/vb/nosrc" --nologo -v q
    dotnet build "$project" -c Release --no-restore -warnaserror --nologo -v q
done
export RICEMATH_FRAME_LIB="$lib"
dotnet target/vb/bin/RiceMath.Frame.Vb.Tests/Release/net10.0/RiceMath.Frame.Vb.Tests.dll "$root"
# The example and its output come from the page.
python3 -I - vb/README.md target/vb/page_example.expected <<'PY'
import re, sys
text = open(sys.argv[1]).read()
sect = text.split("\n## Example\n", 1)[1].split("\n## ", 1)[0]
out = re.search(r"Output:\n\n```text\n(.*?)```", sect, re.S).group(1)
open(sys.argv[2], "w").write(out)
code = re.search(r"```vb\n(.*?)```", sect, re.S).group(1)
open(sys.argv[2] + ".vb", "w").write(code)
PY
if ! cmp -s target/vb/page_example.expected.vb vb/example/Program.vb; then
    echo "vb/example/Program.vb differs from the example on vb/README.md" >&2
    diff target/vb/page_example.expected.vb vb/example/Program.vb >&2 || true
    exit 1
fi
dotnet target/vb/bin/Example/Release/net10.0/Example.dll | diff - target/vb/page_example.expected
echo "Visual Basic: tests and page example passed"
