#!/usr/bin/env bash
# Packs RiceMath.Frame into target/csharp/pkg, checks the metadata and the files, then builds and runs
# the fixture replay against that package folder only, with no library variable.
# Usage: csharp/pack.sh [native-dir]   native-dir holds <rid>/native/<library file> for each platform;
# with no argument the library of this platform in target/release is used (see csharp/pack_test.sh).
set -euo pipefail
cd "$(dirname "$0")/.."
command -v dotnet >/dev/null 2>&1 || { echo "csharp/pack.sh: required tool dotnet is not installed" >&2; exit 1; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
unset RICEMATH_FRAME_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH

if [ -z "${1:-}" ]; then
    bash csharp/pack_test.sh
    exit 0
fi

version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
[ -n "$version" ] || { echo "csharp/pack.sh: no version in Cargo.toml" >&2; exit 1; }
proj_version=$(sed -n 's|^ *<Version>\(.*\)</Version>$|\1|p' csharp/src/RiceMath.Frame.csproj | head -n 1)
[ "$proj_version" = "$version" ] || { echo "csharp/pack.sh: csproj version $proj_version differs from Cargo.toml $version" >&2; exit 1; }

native="$(cd "$1" && pwd)"
pkg="$PWD/target/csharp/pkg"
rm -rf "$pkg" "$PWD/target/csharp/packages"
mkdir -p "$pkg"
dotnet pack csharp/src/RiceMath.Frame.csproj -c Release -p:NativeStage="$native" -o "$pkg"
nupkg="$pkg/RiceMath.Frame.$version.nupkg"
[ -s "$nupkg" ] || { echo "csharp/pack.sh: $nupkg was not made" >&2; exit 1; }

python3 -I - "$nupkg" "$version" "$native" <<'PY'
import os, re, sys, zipfile
nupkg, version, native = sys.argv[1:4]
z = zipfile.ZipFile(nupkg)
names = z.namelist()
spec = z.read(next(n for n in names if n.endswith(".nuspec"))).decode()
def need(cond, msg):
    if not cond:
        sys.exit("csharp/pack.sh: package check failed: " + msg)
need("<id>RiceMath.Frame</id>" in spec, "id")
need(f"<version>{version}</version>" in spec, "version equals Cargo.toml")
need('<license type="expression">MIT OR Apache-2.0</license>' in spec, "licence expression")
need(re.search(r'<repository [^>]*url="https://github.com/ricemath/ricemath-frame"', spec), "repository url")
need(re.search(r"<projectUrl>https://ricemath.com/?</projectUrl>", spec), "project url")
need("<readme>README.md</readme>" in spec and "README.md" in names, "readme")
need("<dependency " not in spec, "no package dependency")
need(any(n.endswith("/RiceMath.Frame.xml") for n in names), "XML documentation")
for rid in sorted(os.listdir(native)):
    for f in os.listdir(os.path.join(native, rid, "native")):
        need(f"runtimes/{rid}/native/{f}" in names, f"native file runtimes/{rid}/native/{f}")
PY

tests=csharp/package-tests/RiceMath.Frame.PackageTests.csproj
dotnet restore "$tests" -p:PackageFolder="$pkg" -p:PackageVersion="$version"
dotnet build "$tests" --no-restore -warnaserror -p:PackageFolder="$pkg" -p:PackageVersion="$version"
dotnet target/csharp/bin/RiceMath.Frame.PackageTests/Debug/net10.0/RiceMath.Frame.PackageTests.dll "$PWD"
