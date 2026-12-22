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
cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include java/src/test/c/reference.c target/release/libricemath_frame_capi.a -ldl -lpthread -lm -o target/java-reference
target/java-reference > target/java-reference.tsv
java --enable-native-access=ALL-UNNAMED -Dricemath.frame.lib="$native_file" -cp target/java com.ricemath.frame.ReferenceTest target/java-reference.tsv
java --enable-native-access=ALL-UNNAMED -cp target/java com.ricemath.frame.LoaderTest "$native_file"
javadoc --release 22 -Xdoclint:all -Werror -quiet -d target/java-doc java/src/main/java/com/ricemath/frame/*.java
jar --create --file target/ricemath-frame.jar -C target/java com/ricemath/frame
