#!/usr/bin/env bash
# Run from the repository root; the C shared library must already be built.
# Packs the library for this platform into target/csharp/pkg, then builds and runs the replay
# against that package folder only, with no library variable set.
set -euo pipefail
command -v dotnet >/dev/null 2>&1 || { printf 'C#: required tool dotnet is not installed\n' >&2; exit 1; }
case "$(uname -m)" in
    aarch64|arm64) arch=arm64 ;;
    *) arch=x64 ;;
esac
case "$(uname -s)" in
    Darwin) rid="osx-$arch"; file=libricemath_frame_capi.dylib ;;
    MINGW*|MSYS*|CYGWIN*) rid="win-$arch"; file=ricemath_frame_capi.dll ;;
    *) rid="linux-$arch"; file=libricemath_frame_capi.so ;;
esac
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
project_version=$(sed -n 's|^ *<Version>\(.*\)</Version>$|\1|p' csharp/src/RiceMath.Frame.csproj | head -n 1)
test -n "$version" && test "$version" = "$project_version" || { printf 'C#: package version %s differs from Cargo.toml version %s\n' "$project_version" "$version" >&2; exit 1; }

stage="$PWD/target/csharp/stage"
pkg="$PWD/target/csharp/pkg"
rm -rf "$PWD/target/csharp/stage" "$PWD/target/csharp/pkg" "$PWD/target/csharp/packages"
mkdir -p "$stage/$rid/native" "$pkg"
cp "target/release/$file" "$stage/$rid/native/$file"
dotnet pack csharp/src/RiceMath.Frame.csproj --nologo -v q -c Release -p:NativeStage="$stage" -o "$pkg"
nupkg="$pkg/RiceMath.Frame.$version.nupkg"
test -s "$nupkg"

# The package metadata and the library file.
listing=$(python3 -m zipfile -l "$nupkg")
printf '%s\n' "$listing" | grep -q "runtimes/$rid/native/$file"
printf '%s\n' "$listing" | grep -q 'README.md'
meta=$(python3 -c "import sys,zipfile
z=zipfile.ZipFile(sys.argv[1])
print(z.read([n for n in z.namelist() if n.endswith('.nuspec')][0]).decode())" "$nupkg")
for field in "<id>RiceMath.Frame</id>" "<version>$version</version>" "<license type=\"expression\">MIT OR Apache-2.0</license>" "<readme>README.md</readme>" "<repository type=\"git\" url=\"https://github.com/ricemath/ricemath-frame\"" "<projectUrl>https://ricemath.com/</projectUrl>"; do
    printf '%s\n' "$meta" | grep -qF "$field" || { printf 'C#: the package metadata lacks %s\n' "$field" >&2; exit 1; }
done
if printf '%s\n' "$meta" | grep -q '<dependency '; then
    printf 'C#: the package has a dependency\n' >&2
    exit 1
fi

# Replay from the package only.
tests=csharp/package-tests/RiceMath.Frame.PackageTests.csproj
dotnet restore "$tests" --nologo -v q -p:PackageFolder="$pkg" -p:PackageVersion="$version"
dotnet build "$tests" --no-restore --nologo -v q -warnaserror -p:PackageFolder="$pkg" -p:PackageVersion="$version"
env -u RICEMATH_FRAME_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH dotnet target/csharp/bin/RiceMath.Frame.PackageTests/Debug/net10.0/RiceMath.Frame.PackageTests.dll "$PWD"
