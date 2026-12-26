#!/usr/bin/env bash
# Usage: sdist_install_check.sh <folder with the .tar.gz> <replay results file>
# Installs the source package in a new virtual environment with no built C library, checks that
# the ctypes layer loads the pyo3 module file, and runs the replay test on it.
set -euo pipefail

[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
folder="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
shopt -s nullglob
archives=("$folder"/*.tar.gz)
shopt -u nullglob
[ "${#archives[@]}" -eq 1 ] || { echo "expected one .tar.gz in $folder, found ${#archives[@]}" >&2; exit 1; }
archive="${archives[0]}"

work="$(mktemp -d)"
unset RICEMATH_FRAME_LIB PYTHONPATH RICEMATH_FRAME_PYO3_DIR
export PYTHONDONTWRITEBYTECODE=1

python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python.exe"

offline=(--offline)
[ "${CARGO_NET_OFFLINE:-}" = "false" ] && offline=()

# maturin is only a program: build the wheel from the unpacked archive. The checked copy of the shared
# number crate (the target of the patch line of Cargo.toml) is not in the archive: copy it from the repository.
mkdir "$work/src" "$work/wheels"
python3 -I -m tarfile -e "$archive" "$work/src"
unpacked=("$work"/src/*/)
mkdir -p "${unpacked[0]}vendor/generated"
cp -R "$repo/vendor/generated/num-core" "${unpacked[0]}vendor/generated/num-core"
(cd "${unpacked[0]}" && maturin build --release "${offline[@]}" --out "$work/wheels")
"$py" -m pip install --no-deps --no-index "$work"/wheels/*.whl

site="$("$py" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')"
[ ! -e "$site/pyrmathframe/_lib" ] || { echo "the install holds pyrmathframe/_lib/" >&2; exit 1; }

cd "$work"
"$py" -c '
import pathlib, importlib.util, pyrmathframe
from pyrmathframe import _native
site = pathlib.Path(pyrmathframe.__file__).resolve().parent
assert "venv" in str(site), f"not the installed package: {site}"
module = pathlib.Path(importlib.util.find_spec("pyrmathframe._native_pyo3").origin).resolve()
loaded = pathlib.Path(_native.load()._name).resolve()
assert loaded == module, f"the ctypes layer loaded {loaded}, not the module file {module}"
print("ctypes layer loaded", loaded)
'
RICEMATH_FRAME_RESULTS="$results" "$py" -m pytest -q -p no:cacheprovider "$repo/python/tests/test_replay.py"
echo "sdist install check passed"
