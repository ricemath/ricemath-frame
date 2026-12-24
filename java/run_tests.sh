#!/usr/bin/env bash
# Run from the repository root; the C shared library must already be built.
set -euo pipefail
for tool in javac java javadoc jar; do
    command -v "$tool" >/dev/null 2>&1 || { printf 'Java: required tool %s is not installed\n' "$tool" >&2; exit 1; }
done
mkdir -p target/java target/java-doc
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/frame/*.java java/src/test/java/com/ricemath/frame/*.java
case "$(uname -s)" in
    Darwin) native_file="$PWD/target/release/libricemath_frame_capi.dylib" ;;
    MINGW*|MSYS*|CYGWIN*) native_file="$PWD/target/release/ricemath_frame_capi.dll" ;;
    *) native_file="$PWD/target/release/libricemath_frame_capi.so" ;;
esac
java --enable-native-access=ALL-UNNAMED -Dricemath.frame.lib="$native_file" -cp target/java com.ricemath.frame.FrameTest
java --enable-native-access=ALL-UNNAMED -Dricemath.frame.lib="$native_file" -cp target/java com.ricemath.frame.UncertainTest
python3 -I tools/gen_java_uncertain.py --check
cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include java/src/test/c/reference.c target/release/libricemath_frame_capi.a -ldl -lpthread -lm -o target/java-reference
target/java-reference > target/java-reference.tsv
java --enable-native-access=ALL-UNNAMED -Dricemath.frame.lib="$native_file" -cp target/java com.ricemath.frame.ReferenceTest target/java-reference.tsv
java --enable-native-access=ALL-UNNAMED -cp target/java com.ricemath.frame.LoaderTest "$native_file"
javadoc --release 22 -Xdoclint:all -Werror -quiet -d target/java-doc java/src/main/java/com/ricemath/frame/*.java
jar --create --file target/ricemath-frame.jar -C target/java com/ricemath/frame
# Jar with the native file under native/<os>-<arch>/, replayed with no property and no library path.
case "$(uname -s)" in Darwin) jar_os=macos ;; MINGW*|MSYS*|CYGWIN*) jar_os=windows ;; *) jar_os=linux ;; esac
case "$(uname -m)" in arm64|aarch64) jar_arch=aarch64 ;; *) jar_arch=x86_64 ;; esac
rm -rf target/java-jar-stage
mkdir -p "target/java-jar-stage/native/$jar_os-$jar_arch"
cp "$native_file" "target/java-jar-stage/native/$jar_os-$jar_arch/"
jar --create --file target/ricemath-frame-native.jar -C target/java com/ricemath/frame -C target/java-jar-stage native
env -u RICEMATH_FRAME_LIB java --enable-native-access=ALL-UNNAMED -Djava.library.path=/nonexistent -cp target/ricemath-frame-native.jar:target/java com.ricemath.frame.LoaderTest probe
python3 -I - <<'PY'
import re, xml.etree.ElementTree as ET
ns = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse("java/pom.xml").getroot()
def text(path):
    node = root.find(path, ns)
    assert node is not None and node.text and node.text.strip(), path
    return node.text.strip()
cargo = re.search(r'^version = "([^"]+)"', open("Cargo.toml").read(), re.M).group(1)
assert text("m:version") == cargo, (text("m:version"), cargo)
assert text("m:groupId") == "com.ricemath" and text("m:artifactId") == "ricemath-frame"
for path in ("m:name", "m:description", "m:url", "m:scm/m:url", "m:developers/m:developer/m:name"):
    text(path)
assert len(root.findall("m:licenses/m:license", ns)) == 2
assert root.find("m:dependencies", ns) is None
print("pom.xml ok, version", cargo)
PY
