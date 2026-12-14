#!/usr/bin/env bash
# Optional Ada checks. Run from the repository root.
set -euo pipefail
step() { printf '\n== %s\n' "$*"; }
step "Ada: version matches Cargo.toml and Alire"
python3 -I - <<'ADA_VERSION'
import re
import tomllib
from pathlib import Path

version = tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
assert tomllib.loads(Path("ada/alire.toml").read_text())["version"] == version
source = Path("ada/src/ricemath_frame.ads").read_text()
assert re.search(r'Version\s*: constant String := "' + re.escape(version) + r'";', source)
ADA_VERSION

# All Ada tools share an output root outside the source tree.
export RICEMATH_ADA_BUILD="$PWD/target/ada"
step "Ada: build with warnings as errors"
if command -v gprbuild >/dev/null 2>&1; then
  nice -n 10 gprbuild -p -P ada/ricemath_frame.gpr -j2
else
  echo "SKIPPED: gprbuild"
fi
step "Ada: gnatformat --check"
if ! command -v gprbuild >/dev/null 2>&1; then
  echo "SKIPPED: gnatformat (requires gprbuild)"
elif command -v gnatformat >/dev/null 2>&1; then
  nice -n 10 gnatformat --check ada/src/*.ads ada/src/*.adb ada/tests/*.ads ada/tests/*.adb
else
  echo "SKIPPED: gnatformat"
fi
step "Ada: gnatcheck"
if ! command -v gprbuild >/dev/null 2>&1; then
  echo "SKIPPED: gnatcheck (requires gprbuild)"
elif command -v gnatcheck >/dev/null 2>&1; then
  nice -n 10 gnatcheck -P ada/ada_tests.gpr \
    ada/src/*.ads ada/src/*.adb ada/tests/*.ads ada/tests/*.adb \
    -o "$RICEMATH_ADA_BUILD/gnatcheck.out" -rules -from=ada/gnatcheck.rules
else
  echo "SKIPPED: gnatcheck"
fi
step "Ada: SPARK silver proofs, level 2"
if ! command -v gprbuild >/dev/null 2>&1; then
  echo "SKIPPED: gnatprove (requires gprbuild)"
elif command -v gnatprove >/dev/null 2>&1; then
  nice -n 10 gnatprove -P ada/ricemath_frame.gpr --mode=silver --level=2 \
    --checks-as-errors=on --warnings=error -j2
else
  echo "SKIPPED: gnatprove"
fi
step "Ada: AUnit Float and Long_Float tests"
if ! command -v gprbuild >/dev/null 2>&1; then
  echo "SKIPPED: AUnit (requires gprbuild)"
else
  # Resolve AUnit without fetching it or relying on an installation path.
  mkdir -p "$RICEMATH_ADA_BUILD"
  printf 'with "aunit"; project Aunit_Probe is end Aunit_Probe;\n' > "$RICEMATH_ADA_BUILD/aunit_probe.gpr"
  if gprbuild -q -P "$RICEMATH_ADA_BUILD/aunit_probe.gpr" >/dev/null 2>&1; then
    nice -n 10 gprbuild -p -P ada/ada_tests.gpr -j2
    "$RICEMATH_ADA_BUILD/bin/run_tests"
  else
    echo "SKIPPED: AUnit"
  fi
fi

