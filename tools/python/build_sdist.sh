#!/usr/bin/env bash
# Build a source archive without maturin colliding with Python-side licence copies.
set -euo pipefail

[ "$#" -eq 1 ] || { echo "usage: $0 <output folder>" >&2; exit 2; }
repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
out="$1"
if [[ "$out" != /* ]]; then out="$PWD/$out"; fi
mkdir -p "$out"
saved=()
restore() {
  local name
  for name in "${saved[@]}"; do
    if [ -e "$repo/python/$name" ]; then
      echo "build_sdist: refusing to overwrite python/$name during restore" >&2
      return 1
    fi
    mv "$repo/.${name}.sdist-tmp" "$repo/python/$name"
  done
}
trap restore EXIT
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ -e "$repo/python/$name" ]; then
    mv "$repo/python/$name" "$repo/.$name.sdist-tmp"
    saved+=("$name")
  fi
done
(cd "$repo/python" && "${MATURIN:-maturin}" sdist --out "$out")
