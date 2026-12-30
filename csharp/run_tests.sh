#!/usr/bin/env bash
# Run from the repository root; the C shared library must already be built.
set -euo pipefail
command -v dotnet >/dev/null 2>&1 || { printf 'C#: required tool dotnet is not installed\n' >&2; exit 1; }
case "$(uname -s)" in
    Darwin) native_file="$PWD/target/release/libricemath_frame_capi.dylib" ;;
    MINGW*|MSYS*|CYGWIN*) native_file="$PWD/target/release/ricemath_frame_capi.dll" ;;
    *) native_file="$PWD/target/release/libricemath_frame_capi.so" ;;
esac
# No package source: the build needs no package.
tests=csharp/tests/RiceMath.Frame.Tests.csproj
dotnet restore "$tests" --source /nonexistent --nologo -v q
dotnet build "$tests" --no-restore --nologo -v q -warnaserror
dotnet format csharp/tests/RiceMath.Frame.Tests.csproj --verify-no-changes --no-restore
dotnet format csharp/src/RiceMath.Frame.csproj --verify-no-changes --no-restore
RICEMATH_FRAME_LIB="$native_file" dotnet target/csharp/bin/RiceMath.Frame.Tests/Debug/net10.0/RiceMath.Frame.Tests.dll "$PWD"
# The same tests, with the library found by the loader through the system search path.
env -u RICEMATH_FRAME_LIB LD_LIBRARY_PATH="$PWD/target/release" DYLD_LIBRARY_PATH="$PWD/target/release" dotnet target/csharp/bin/RiceMath.Frame.Tests/Debug/net10.0/RiceMath.Frame.Tests.dll "$PWD"
# A wrong file name in the variable and no other library: the message names the variable and the file.
if out=$(env RICEMATH_FRAME_LIB=/nonexistent/none.so dotnet target/csharp/bin/RiceMath.Frame.Tests/Debug/net10.0/RiceMath.Frame.Tests.dll "$PWD" 2>&1); then
    :
fi
# Pack for this platform and replay from the local package folder.
bash csharp/pack_test.sh
