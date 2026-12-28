set -euo pipefail
cd "$(dirname "$0")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "Kotlin: javac is not installed" >&2; exit 1; }
command -v java >/dev/null 2>&1 || { echo "Kotlin: java is not installed" >&2; exit 1; }
command -v cc >/dev/null 2>&1 || { echo "Kotlin: cc is not installed" >&2; exit 1; }
command -v python3 >/dev/null 2>&1 || { echo "Kotlin: python3 is not installed" >&2; exit 1; }
command -v cargo >/dev/null 2>&1 || { echo "Kotlin: cargo is not installed" >&2; exit 1; }

kotlinc_path=$(readlink -f "$(command -v kotlinc)")
stdlib=$(readlink -f "$(dirname "$kotlinc_path")/../lib/kotlin-stdlib.jar")
if [[ ! -f "$stdlib" ]]; then
    echo "Kotlin: kotlin-stdlib.jar is not in ../lib beside kotlinc" >&2
    exit 1
fi

python3 -I tools/gen_kotlin.py --check

cargo build --release --offline --locked -p ricemath-frame-capi

mkdir -p target/kotlin/java target/kotlin/classes target/kotlin/example
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/frame/*.java

cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include \
    java/src/test/c/reference.c target/release/libricemath_frame_capi.a \
    -ldl -lpthread -lm -o target/kotlin/java-reference
target/kotlin/java-reference > target/kotlin/java-reference.tsv

CP="target/kotlin/java:${stdlib}"
kotlinc -Werror -jvm-target 22 -cp "$CP" -d target/kotlin/classes \
    kotlin/src/main/kotlin/com/ricemath/frame/kotlin/Types.kt \
    kotlin/src/main/kotlin/com/ricemath/frame/kotlin/Frame.kt \
    kotlin/src/test/kotlin/com/ricemath/frame/kotlin/Replay.kt \
    kotlin/src/test/kotlin/com/ricemath/frame/kotlin/TestMain.kt

case "$(uname -s)" in
    Darwin) native="$PWD/target/release/libricemath_frame_capi.dylib" ;;
    MINGW*|MSYS*|CYGWIN*) native="$PWD/target/release/ricemath_frame_capi.dll" ;;
    *) native="$PWD/target/release/libricemath_frame_capi.so" ;;
esac
RUNCP="target/kotlin/classes:${CP}"
run_test() {
    java --enable-native-access=ALL-UNNAMED -Dricemath.frame.lib="$native" -cp "$RUNCP" \
        com.ricemath.frame.kotlin.TestMainKt "$@"
}
run_test coverage
run_test replay target/kotlin/java-reference.tsv
run_test errors
run_test page

python3 -I - <<'PY'
from pathlib import Path
text = Path("kotlin/README.md").read_text(encoding="utf-8")
start = text.index("## Example")
kotlin = text.index("```kotlin\n", start)
kotlin_end = text.index("\n```", kotlin + len("```kotlin\n"))
code = text[kotlin + len("```kotlin\n"):kotlin_end]
if not code.endswith("\n"):
    code += "\n"
out_at = text.index("```text\n", kotlin_end)
out_end = text.index("\n```", out_at + len("```text\n"))
expected = text[out_at + len("```text\n"):out_end]
if not expected.endswith("\n"):
    expected += "\n"
out = Path("target/kotlin")
(out / "Example.kt").write_text(code, encoding="utf-8")
(out / "example.expected").write_text(expected, encoding="utf-8")
PY
kotlinc -Werror -jvm-target 22 -cp "$RUNCP" -d target/kotlin/example target/kotlin/Example.kt
java --enable-native-access=ALL-UNNAMED -Dricemath.frame.lib="$native" \
    -cp "target/kotlin/example:${RUNCP}" ExampleKt > target/kotlin/example.actual
diff -u target/kotlin/example.expected target/kotlin/example.actual
echo "Kotlin: tests and example passed"
