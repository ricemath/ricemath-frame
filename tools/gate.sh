#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

for tool in c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove \
  python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier \
  qemu-aarch64 aarch64-linux-gnu-gcc R Rscript gfortran fpm cobc; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu \
  aarch64-unknown-linux-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
Rscript -e "library(testthat)" >/dev/null 2>&1 || fail "required R package testthat is missing"
python3 -c 'import setuptools, wheel' >/dev/null 2>&1 || fail "required Python modules setuptools and wheel are missing"
for package in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$package" ] || fail "required JavaScript package $package is missing"
done
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is missing"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is missing"

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "the vendored shared number crate matches its SNAPSHOT (standard-library check)"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/third_party_notices.py --check

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py
for workflow in .github/workflows/*.yml; do
  [ -f "$workflow" ] || continue
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ "$line" =~ ^[[:space:]]*(-[[:space:]]*)?uses: ]]; then
      [[ "$line" =~ ^[[:space:]]*(-[[:space:]]*)?uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_./-]+)?@[[:xdigit:]]{40}[[:space:]]+\#[[:space:]]+[^[:space:]].*$ ]] || fail "$workflow: workflow action must use a full commit hash and # TAG"
    fi
  done < "$workflow"
done

step "wheels workflow publishes on py-v tags with trusted publishing"
node --input-type=module <<'WHEELS_PUBLISH'
import { readFileSync } from 'node:fs';
const text = readFileSync('.github/workflows/wheels.yml', 'utf8');
const fail = (why) => { console.error(`gate: ERROR: wheels.yml: ${why}`); process.exitCode = 1; };
if (!/^\s*tags:\s*\[["']py-v\*["']\]\s*$/m.test(text)) fail("trigger must be tags ['py-v*']");
if (/["']v\*["']/.test(text)) fail("the v* tag trigger must be removed");
if (!/^\s*workflow_dispatch:/m.test(text)) fail("workflow_dispatch trigger is missing");
const jobs = text.split(/^  (?=[a-z][a-z-]*:\s*$)/m).slice(1);
const publish = jobs.find((j) => j.startsWith('publish:'));
if (!publish) fail("job publish is missing");
else {
  if (!/needs:\s*wheels\b/.test(publish)) fail("publish must need the build job wheels");
  if (!/startsWith\(github\.ref, 'refs\/tags\/py-v'\)/.test(publish)) fail("publish must run only on refs/tags/py-v");
  if (!/name:\s*pypi\b/.test(publish) || !/url:\s*https:\/\/pypi\.org\/p\/pyrmathframe\b/.test(publish)) fail("publish environment must be pypi with the pyrmathframe url");
  if (!/python3 .*pyproject\.toml/.test(publish)) fail("publish must check the version in python/pyproject.toml");
  if (!/pypa\/gh-action-pypi-publish@/.test(publish)) fail("publish must use pypa/gh-action-pypi-publish");
  if (!/^\s*id-token:\s*write\b/m.test(publish)) fail("publish needs id-token: write");
}
for (const block of jobs) {
  const name = block.split(':')[0];
  if (name !== 'publish' && /id-token:\s*write/.test(block)) fail(`only publish may hold id-token: write (found in ${name})`);
}
WHEELS_PUBLISH

step "python/pyproject.toml has the version of the root Cargo.toml"
python3 -I - <<'PY_VERSION'
import sys
import tomllib
from pathlib import Path

crate = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
python = tomllib.loads(Path("python/pyproject.toml").read_text(encoding="utf-8"))["project"]["version"]
if python != crate:
    sys.exit(f"gate: ERROR: python/pyproject.toml version {python} differs from Cargo.toml version {crate}")
PY_VERSION

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY'
import json
import re
import sys
from pathlib import Path


def fail(message):
    sys.stderr.write(f"release files: {message}\n")
    sys.exit(1)


def unquote(value):
    value = value.strip()
    if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
        return value[1:-1]
    return value


def citation_fields(text):
    fields = {}
    for line in text.splitlines():
        if not line or line[0] in " \t":
            continue
        key, sep, value = line.partition(":")
        if sep:
            fields[key] = value.strip()
    return fields


def blank_scalar(value):
    return value in ("", '""', "''")


citation_path = Path("CITATION.cff")
zenodo_path = Path(".zenodo.json")
if not citation_path.is_file():
    fail("CITATION.cff is missing")
if not zenodo_path.is_file():
    fail(".zenodo.json is missing")

citation = citation_path.read_text(encoding="utf-8")
fields = citation_fields(citation)
if unquote(fields.get("cff-version", "")) != "1.2.0":
    fail("CITATION.cff cff-version must be 1.2.0")
title = unquote(fields.get("title", ""))
if not title:
    fail("CITATION.cff needs a title")
if unquote(fields.get("license", "")) != "MIT OR Apache-2.0":
    fail('CITATION.cff license must be "MIT OR Apache-2.0"')
owner = re.compile(r"^[ \t]*(orcid|doi|date-released)[ \t]*:[ \t]*(.*)$")
for line in citation.splitlines():
    match = owner.match(line)
    if match and not blank_scalar(match.group(2).strip()):
        fail(f"CITATION.cff {match.group(1)} must be absent or empty")

try:
    zenodo = json.loads(zenodo_path.read_text(encoding="utf-8"))
except json.JSONDecodeError as exc:
    fail(f".zenodo.json is not JSON ({exc})")
if not isinstance(zenodo, dict):
    fail(".zenodo.json must be a JSON object")
if zenodo.get("title") != title:
    fail(".zenodo.json title must equal the title of CITATION.cff")
if zenodo.get("license") != "MIT OR Apache-2.0":
    fail('.zenodo.json license must be "MIT OR Apache-2.0"')
for key in ("doi", "publication_date"):
    if zenodo.get(key, "") != "":
        fail(f".zenodo.json {key} must be empty")
creators = zenodo.get("creators", [])
if not isinstance(creators, list):
    fail(".zenodo.json creators must be a list")
for index, creator in enumerate(creators):
    if not isinstance(creator, dict) or creator.get("orcid", "") != "":
        fail(f".zenodo.json creators[{index}].orcid must be empty")
PY

step "crates.io package: file list and size"
python3 -I - <<'PY'
import fnmatch
import os
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path


def fail(message):
    sys.stderr.write(f"crates.io package: {message}\n")
    sys.exit(1)


ALLOWED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/")
# Extra paths of the include list in Cargo.toml (none).
EXTRA = ()
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def extra(path):
    return any(
        fnmatch.fnmatchcase(path, pattern) and path.count("/") == pattern.count("/")
        for pattern in EXTRA
    )


result = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True,
    text=True,
    check=False,
)
if result.returncode != 0:
    fail(f"cargo package --list failed (exit {result.returncode}): {result.stderr.strip()}")
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    if path not in ALLOWED and not path.startswith(FOLDERS) and not extra(path):
        fail(f"path {path} is not allowed in the package")
for path in REQUIRED:
    if path not in paths:
        fail(f"required path {path} is not in the package")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY

step "crates.io package: unpack it and run its tests as a user gets them (no python3, node or git)"
# The copy of vendor/generated/num-core into the unpacked folder is for this test only: ricemath-core 0.1.3
# is not on crates.io yet, and cargo does not use [patch.crates-io] of a package manifest.
package_patch='patch.crates-io.ricemath-core.path="vendor/generated/num-core"'
package_root="$PWD"
cargo package --no-verify --allow-dirty --offline --config "$package_patch" >/dev/null
package_files=(target/package/ricemath-frame-*.crate)
[ "${#package_files[@]}" -eq 1 ] && [ -f "${package_files[0]}" ] \
  || fail "expected exactly one ricemath-frame .crate file"
package_tmp="$(mktemp -d)"
package_bin="$(mktemp -d)"
tar -xzf "${package_files[0]}" -C "$package_tmp"
package_dir=("$package_tmp"/ricemath-frame-*/)
[ "${#package_dir[@]}" -eq 1 ] || fail "the package holds not exactly one folder"
mkdir -p "${package_dir[0]}vendor/generated"
cp -R vendor/generated/num-core "${package_dir[0]}vendor/generated/num-core"
for program in cargo rustc cc gcc ld as ar; do
  program_path="$(command -v "$program" || true)"
  [ -n "$program_path" ] && ln -s "$program_path" "$package_bin/$program"
done
package_log="$package_tmp/test.log"
(
  cd "${package_dir[0]}"
  PATH="$package_bin" CARGO_TARGET_DIR="$package_root/target/package-test" \
    cargo test --offline --config "$package_patch"
) >"$package_log" 2>&1 || { tail -40 "$package_log" >&2; fail "tests of the unpacked package failed"; }
package_tests="$(awk '/^test result: ok\./ { n += $4 } END { print n + 0 }' "$package_log")"
[ "$package_tests" -gt 0 ] || fail "the unpacked package ran no test"
echo "unpacked package: $package_tests tests passed"
rm -rf "$package_tmp" "$package_bin"

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "source register: every public function has an entry or a gap line (standard-library check)"
python3 -I tools/bibliography.py --check

step "plain-language pages: self-test and check (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "user-facing text has no internal work words"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "COBOL: fixtures and C results through GnuCOBOL 3 or later, static and shared library"
require_tool cobc
cobc_line=$(cobc --version) || fail "cannot run cobc --version"
cobc_line=${cobc_line%%$'\n'*}
cobc_version=${cobc_line##* }
cobc_version=${cobc_version%%.*}
[[ "$cobc_version" =~ ^[0-9]+$ ]] && [ "$cobc_version" -ge 3 ] || fail "required tool cobc is older than GnuCOBOL 3"
cargo build --offline --locked $J --release -p ricemath-frame-capi
bash cobol/run_tests.sh

step "workflow files name no retired macOS runner (standard-library check)"
python3 -I tools/check_runners.py
python3 -I tools/check_runners.py --self-test

step "workflow files are valid YAML with a jobs mapping (PyYAML check)"
python3 -I tools/check_workflow_yaml.py --self-test
python3 -I tools/check_workflow_yaml.py .github/workflows

step "before-script-linux keeps the shell in its folder (standard-library check)"
python3 -I tools/check_before_script_cd.py --self-test
python3 -I tools/check_before_script_cd.py

step "npm workflow publishes only from tag npm-v with environment npm (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"; fi
for f in $JS_FILES; do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
# The old prefix is split in two parts so this gate line does not name it; the match is case-sensitive.
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

export RICEMATH_REPO_TESTS=1
step "minimum supported Rust version: release workspace libraries"
python3 -I - <<'PY_MSRV'
import os
import subprocess
import sys
import tomllib
from pathlib import Path

version = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["package"]["rust-version"]
toolchain = version if version.count(".") == 2 else f"{version}.0"
installed = subprocess.run(
    ["rustup", "toolchain", "list"], capture_output=True, text=True, check=True
).stdout.splitlines()
if not any(line.split()[0] == toolchain or line.split()[0].startswith(f"{toolchain}-") for line in installed):
    if os.environ.get("CI", "").lower() == "true":
        sys.exit(f"gate: ERROR: Rust toolchain {toolchain} is not installed")
    print(f"MSRV check not run: Rust toolchain {toolchain} is not installed")
else:
    result = subprocess.run(
        ["cargo", "check", "--offline", "--locked", "--release", "--workspace", "--lib"],
        env={**os.environ, "RUSTUP_TOOLCHAIN": toolchain, "CARGO_TARGET_DIR": "target/msrv"},
        check=False,
    )
    if result.returncode:
        sys.exit(result.returncode)
    print(f"MSRV check ran with Rust {toolchain}")
PY_MSRV

step "cargo test"
cargo test --offline --locked $J --workspace

step "batch benchmark document and README checks"
cargo test --offline --locked $J --bench batch

step "validation report equals docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "SIMD: AVX2, forced scalar, and no_std fallback"
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --features simd
RICEMATH_FORCE_SCALAR=1 cargo test --offline --locked $J --features simd --test batch
cargo test --offline --locked $J --no-default-features --features simd --test batch

step "SIMD: ARM64 NEON lint and batch tests under QEMU"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu"
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch
cargo test --offline --locked $J --release --target aarch64-unknown-linux-gnu --features simd --test batch
RICEMATH_FORCE_SCALAR=1 cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --test batch

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_capi_uncertain.py --check
python3 -I tools/gen_keep.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-frame-capi
mkdir -p target/capi

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_frame_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: uncertain header, C99 and C++ programs with a second header of the same types"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -I capi/tests capi/tests/uncertain_smoke.c target/release/libricemath_frame_capi.a -ldl -lpthread -lm -o target/capi/uncertain_smoke
target/capi/uncertain_smoke
g++ -std=c++11 -Wall -Wextra -Werror -I capi/include -I capi/tests -x c++ capi/tests/uncertain_smoke.c -x none target/release/libricemath_frame_capi.a -ldl -lpthread -lm -o target/capi/uncertain_smoke_cpp
target/capi/uncertain_smoke_cpp

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-frame-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_frame_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_frame_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_frame_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "Java: Java 22 FFM, header coverage, fixture replay, errors, threads and javadoc"
require_tool javac
require_tool java
require_tool javadoc
require_tool jar
bash java/run_tests.sh

step "C#: .NET binding, header coverage, fixture replay, errors, threads (csharp/)"
require_tool dotnet
python3 -I tools/gen_csharp_uncertain.py --check
bash csharp/run_tests.sh
bash csharp/pack.sh

step "Fortran: generated files are current, build, tests and README example (fortran/)"
python3 -I fortran/tools/gen.py --check
python3 -I fortran/tools/gen_uncertain.py --check
require_tool gnatmake
mkdir -p target/ada-uncertain
gnatmake -q -gnat2022 -gnatwa -gnata -D target/ada-uncertain -Iada/src -Iada/tests ada/tests/uncertain_tests.adb -o target/ada-uncertain/uncertain_tests -largs target/release/libricemath_frame_capi.a -ldl -lpthread -lm
target/ada-uncertain/uncertain_tests tests/data/uncertain_reference.tsv
python3 -I tools/check_uncertain_scope_forms.py
python3 -I tools/check_ada_uncertain_coverage.py
python3 -I tools/check_ada_uncertain_coverage.py --self-test
mkdir -p target/ada-page
gnatmake -q -gnat2022 -gnatwa -gnata -D target/ada-page -Iada/src -Iada/tests ada/tests/page_example.adb -o target/ada-page/page_example
target/ada-page/page_example | diff - ada/tests/page_example.expected
# docs/ada.md, "Linking the C library": the program of the page is built with the page's command
# (main.adb copied into a folder; the -I and -largs paths are absolute) and its output is compared
# with the output block of the page.
ada_root=$PWD
mkdir -p target/ada-doc
python3 -I - "$ada_root" <<'ADA_DOC_PAGE'
import re, sys
from pathlib import Path
root = Path(sys.argv[1])
page = (root / "docs/ada.md").read_text()
program = re.search(r"program is `ada/examples/uncertain_page\.adb`.*?```ada\n(.*?)```", page, re.S).group(1)
output = re.search(r"Output of the program:\n\n```text\n(.*?)```", page, re.S).group(1)
assert program == (root / "ada/examples/uncertain_page.adb").read_text(), "page program differs from the file"
(root / "target/ada-doc/main.adb").write_text(program)
(root / "target/ada-doc/expected.txt").write_text(output)
ADA_DOC_PAGE
(cd target/ada-doc && gnatmake -q -gnat2022 -gnatwa -I"$ada_root/ada/src" main.adb -largs "$ada_root/target/release/libricemath_frame_capi.a" -ldl -lpthread -lm)
target/ada-doc/main | diff target/ada-doc/expected.txt -
F_LIB="$PWD/target/release"
F_LINK="-L$F_LIB -Wl,-rpath,$F_LIB"
(cd fortran && fpm test --c-flag "-I$PWD/../capi/include" --link-flag "$F_LINK")
(cd fortran && fpm run --example cantilever --link-flag "$F_LINK") > /dev/null
awk '
  $0 == "<!-- expected output of fortran/example/cantilever.f90 -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' fortran/README.md > target/capi/fortran.expected
test -s target/capi/fortran.expected
# The second run builds nothing; the filter drops any progress line of fpm.
(cd fortran && fpm run --example cantilever --link-flag "$F_LINK") \
  | grep -E '^(tip|wall|rejected|error)' > target/capi/fortran.actual
diff -u target/capi/fortran.expected target/capi/fortran.actual

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for copy in go/testdata/fixtures/*; do
  original="tests/fixtures/$(basename "$copy")"
  cmp -s "$copy" "$original" || fail "$copy differs from $original"
done

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar --output="$tmp/go.tar" HEAD go
tar -xf "$tmp/go.tar" -C "$tmp"
(
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/frame
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$tmp"

step "Ada: crate, lint, SPARK and AUnit"
bash ada/gate.sh

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release -p ricemath-frame-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_frame_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-frame-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/fixture_results.tsv

step "WebAssembly: example of docs/wasm.md, output as in the document"
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
node wasm/js/example.mjs target/wasm/ricemath_frame_wasm.wasm > target/wasm/example.actual
diff -u target/wasm/example.expected target/wasm/example.actual
node --test wasm/tests/readme.mjs
node --test wasm/tests/uncertain.mjs

step "Python: every public name of pyrmathframe has a complete type (pyright --verifytypes)"
command -v pyright >/dev/null 2>&1 || fail "required tool pyright is not installed (the type completeness step is not skipped)"
types_report=$(PYTHONPATH=python pyright --verifytypes pyrmathframe --ignoreexternal) || fail "pyright --verifytypes failed"
printf '%s\n' "$types_report"
printf '%s\n' "$types_report" | grep -Eq 'Type completeness score: 100(\.0+)?%$' || fail "pyrmathframe public types are not 100 percent complete"

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python

step "Python: pyo3 module pyrmathframe._native_pyo3 (build, lint, exception class and API parity tests)"
PYO3_BUILD=(--offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3-build)
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy "${PYO3_BUILD[@]}" -- -D warnings
cargo build "${PYO3_BUILD[@]}" --release
cargo metadata --offline --no-deps --format-version 1 | python3 -I -c 'import json, sys; m = [p["manifest_path"] for p in json.load(sys.stdin)["packages"] if "/python/pyo3/" in p["manifest_path"]]; sys.exit(f"python/pyo3 is a root workspace member: {m}" if m else 0)'
mkdir -p target/pyo3
cp target/pyo3-build/release/lib_native_pyo3.so target/pyo3/_native_pyo3.abi3.so
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FRAME_PYO3_DIR="$PWD/target/pyo3" RICEMATH_FRAME_LIB="$PWD/target/release/libricemath_frame_capi.so" python3 -m pytest -q -p no:cacheprovider python/tests/test_bdd_pyo3_errors.py python/tests/test_bdd_pyo3_api_parity.py

step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-frame-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FRAME_LIB="$PWD/target/release/libricemath_frame_capi.so" RICEMATH_FRAME_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider --ignore=python/tests/test_bdd_pyo3_errors.py --ignore=python/tests/test_bdd_pyo3_api_parity.py --ignore=python/tests/test_bdd_pyo3_wheel.py python/tests

step "licence files: the npm package and the C archive carry NOTICE"
grep -q 'cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/' wasm/build-npm.sh || fail "wasm/build-npm.sh does not copy NOTICE into wasm/js/"
grep -q 'cp LICENSE-MIT LICENSE-APACHE NOTICE "$package/"' .github/workflows/c-release.yml || fail "c-release.yml does not copy NOTICE into the C archive"

step "Python: maturin wheel (pyo3 module and ctypes layer), install and replay through pyrmathframe._native_pyo3"
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
cmp -s LICENSE-MIT python/LICENSE-MIT || fail "python/LICENSE-MIT differs from LICENSE-MIT"
cmp -s LICENSE-APACHE python/LICENSE-APACHE || fail "python/LICENSE-APACHE differs from LICENSE-APACHE"
cmp -s NOTICE python/NOTICE || fail "python/NOTICE differs from NOTICE"
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is missing"
mkdir -p target/wheels target/wheel-run python/pyrmathframe/_lib
find target/wheels -maxdepth 1 -name 'pyrmathframe-*.whl' -delete
# The ctypes layer loads the C library from pyrmathframe/_lib/ (ignored by git); maturin puts it in the wheel.
cp target/release/libricemath_frame_capi.so python/pyrmathframe/_lib/libricemath_frame_capi.so
REPO="$PWD"
(cd python && maturin build --quiet --release --offline --locked --target-dir "$REPO/target/pyo3-build" --out "$REPO/target/wheels")
shopt -s nullglob
WHEELS=(target/wheels/pyrmathframe-0.2.0-cp311-abi3-*.whl)
shopt -u nullglob
[ "${#WHEELS[@]}" -eq 1 ] || fail "expected exactly one pyrmathframe-0.2.0-cp311-abi3-*.whl, found ${#WHEELS[@]}"
# The listing is read into a variable first: grep -q closing a pipe early makes zipfile -l fail on EPIPE.
WHEEL_LISTING="$(python3 -m zipfile -l "${WHEELS[0]}")"
grep -q '^pyrmathframe/_native_pyo3\.abi3\.so ' <<<"$WHEEL_LISTING" || fail "${WHEELS[0]} holds no pyo3 module"
grep -q '^pyrmathframe/_lib/libricemath_frame_capi\.so ' <<<"$WHEEL_LISTING" || fail "${WHEELS[0]} holds no pyrmathframe/_lib/ library"
python3 - "${WHEELS[0]}" <<'WHEEL_NOTICES'
import sys
import zipfile
from pathlib import Path

with zipfile.ZipFile(sys.argv[1]) as wheel:
    for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        matches = [path for path in wheel.namelist() if path.rsplit("/", 1)[-1] == name]
        if len(matches) != 1:
            sys.exit(f"gate: ERROR: wheel contains {len(matches)} copies of {name}")
        if wheel.read(matches[0]) != Path(name).read_bytes():
            sys.exit(f"gate: ERROR: wheel {name} differs from root {name}")
WHEEL_NOTICES
echo "wheel: ${WHEELS[0]}"
python3 -m venv --clear --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install -q --no-deps --no-index "${WHEELS[0]}"
(
  cd target/wheel-run
  env -u RICEMATH_FRAME_LIB -u RICEMATH_FRAME_PYO3_DIR -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 "$REPO/target/wheel-venv/bin/python" -c \
    'import pathlib, sys, pyrmathframe; p = pathlib.Path(pyrmathframe.__file__).resolve(); n = sys.modules.get("pyrmathframe._native_pyo3"); print("imported from", p, "native", n and n.__file__); sys.exit("pyrmathframe is not the installed wheel" if "wheel-venv" not in str(p) else "pyrmathframe._native_pyo3 is not in use" if n is None or pyrmathframe._NATIVE is not n else 0)'
  env -u RICEMATH_FRAME_LIB -u RICEMATH_FRAME_PYO3_DIR -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 \
    RICEMATH_FRAME_WHEEL="$REPO/${WHEELS[0]}" RICEMATH_FRAME_RESULTS="$REPO/target/python/fixture_results.tsv" \
    "$REPO/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider "$REPO/python/tests/test_replay.py" "$REPO/python/tests/test_bdd_pyo3_wheel.py"
)

step "Python: source package holds the Rust sources and no built library, installs with no C library, replays"
cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3-build --no-default-features --features free-threaded
rm -rf target/sdist-gate 2>/dev/null || true
bash tools/python/build_sdist.sh "$REPO/target/sdist-gate"
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cmp -s "$name" "python/$name" || fail "source package build did not restore python/$name"
done
python3 -I - target/sdist-gate <<'SDIST_CONTENT'
import sys, tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    sys.exit(f"gate: ERROR: expected one source package, found {len(archives)}")
with tarfile.open(archives[0]) as tar:
    members = tar.getnames()
    names = [name.split("/", 1)[1] for name in members if "/" in name]
required = ["Cargo.toml", "Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs", "capi/Cargo.toml",
            "capi/src/lib.rs", "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "python/pyo3/src/lib.rs",
            "python/pyo3/src/keep.rs", "vendor/generated/num-core/Cargo.toml"]
missing = [name for name in required if name not in names]
if missing:
    sys.exit(f"gate: ERROR: the source package lacks {missing}")
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    root_count = sum(member.endswith("/" + name) and member.count("/") == 1 for member in members)
    if root_count != 1:
        sys.exit(f"gate: ERROR: source package contains {root_count} copies of {name} at archive root")
built = [name for name in names if name.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if built:
    sys.exit(f"gate: ERROR: the source package holds built files {built}")
print("source package:", archives[0], len(names), "files")
SDIST_CONTENT
python3 -I <<'SDIST_WORKFLOW'
import re
import sys
from pathlib import Path

pattern = re.compile(r"\b(?:python(?:3)?\s+-m\s+)?maturin\s+sdist\b")
for workflow in Path(".github/workflows").glob("*.yml"):
    if pattern.search(workflow.read_text(encoding="utf-8")):
        sys.exit(f"gate: ERROR: {workflow} runs maturin sdist directly")
print("source package workflows: wrapper used")
SDIST_WORKFLOW
bash tools/python/sdist_install_check.sh target/sdist-gate target/python/fixture_results.tsv

PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do perl -Iperl/lib -c "$f"; done
for f in $(find perl -type f -name '*.pm' | sort); do
  if ! out=$(podchecker -warnings -warnings "$f" 2>&1); then
    printf '%s\n' "$out"; exit 1
  fi
  if printf '%s\n' "$out" | grep -Eq '\*\*\* (ERROR|WARNING)'; then
    printf '%s\n' "$out"; exit 1
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
for f in $PERL_FILES; do
  perl -ne '
    if (/\#\#\s*no\s+critic\b/xms &&
        !/\#\#\s*no\s+critic\s+\(\s*\w+(?:::\w+)+\s*\)\s+--\s+\S/xms) {
      die "$ARGV:$.: lint exception needs a named policy and a reason\n";
    }
    close ARGV if eof;
  ' "$f"
done
perlcritic --profile perl/.perlcriticrc $PERL_FILES

step "Perl: perltidy -st shows no change"
for f in $PERL_FILES; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-frame-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-frame-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_FRAME_LIB="$PWD/target/release/libricemath_frame_capi.so" RICEMATH_FRAME_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball smoke test"
(
  PERL_DIST_TMP=$(mktemp -d)
  PERL_UNPACK_TMP=$(mktemp -d)
  cp -R perl "$PERL_DIST_TMP/perl"
  case "$(uname -s)" in
    Darwin) PERL_NATIVE="$PWD/target/release/libricemath_frame_capi.dylib" ;;
    MINGW*|MSYS*|CYGWIN*) PERL_NATIVE="$PWD/target/release/ricemath_frame_capi.dll" ;;
    *) PERL_NATIVE="$PWD/target/release/libricemath_frame_capi.so" ;;
  esac
  cd "$PERL_DIST_TMP/perl"
  perl Makefile.PL
  make -j 2 distcheck
  make -j 2 dist
  tar -xzf Math-RiceMath-Frame-v0.2.0.tar.gz -C "$PERL_UNPACK_TMP"
  cd "$PERL_UNPACK_TMP/Math-RiceMath-Frame-v0.2.0"
  perl Makefile.PL
  env -u RICEMATH_FRAME_RESULTS RICEMATH_FRAME_LIB="$PERL_NATIVE" make -j 2 test
)

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
if grep -rnE 'mh:ignore_style' matlab --include='*.m' | grep -vE 'mh:ignore_style +-- +[^ ]'; then exit 1; fi
if grep -rnE 'pragma Justify' matlab --include='*.m' | grep -vE 'Justify\(mh_[a-z]+, "[^"]+", "[^"]+"\)'; then exit 1; fi
mh_style matlab
mh_lint matlab
mh_metric --ci matlab
step "MATLAB: MEX gateway C lint"
OCT_INC="$(mkoctfile -p OCTINCLUDEDIR)"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -isystem "$OCT_INC" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$OCT_INC"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_INC -I "$OCT_INC" --suppress="*:$OCT_INC/*" matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-frame-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_frame_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_frame_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-frame-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_FRAME_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi
step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
step "Excel: eslint (typescript-eslint strict) and prettier --check"
while IFS= read -r f; do
  awk '
    /eslint-disable/ && !/^[[:space:]]*\/\/ eslint-disable-next-line [@a-zA-Z0-9_][@a-zA-Z0-9_/-]*(, *[@a-zA-Z0-9_][@a-zA-Z0-9_/-]*)* -- [^[:space:]].*$/ {
      printf "%s:%d: lint exception needs named rules and -- reason\n", FILENAME, FNR
      bad = 1
    }
    END { exit bad }
  ' "$f"
done < <(find excel -type f \( -name '*.ts' -o -name '*.mjs' -o -name '*.js' \))
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: excel/manifest.xml is not present"
fi
step "Excel: custom functions under Node over the wasm module"
RICEMATH_FRAME_WASM="$PWD/target/wasm/ricemath_frame_wasm.wasm" RICEMATH_FRAME_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
# A shared link imports libgcc_s_seh-1.dll. Wine then fails LoadLibrary with error 126.
XLL_FLAGS="-std=c11 -O2 -static-libgcc -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-frame-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-frame-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_frame_capi.a"
$XLL_CC $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_frame.xll
$XLL_CC $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_INCLUDE="$(dirname "$("$XLL_CC" -print-file-name=libkernel32.a)")/../include"
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_INCLUDE"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -D_WIN64 -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-frame-wasm --example fixture_results > target/xll/fixture_results.tsv
XLL_SECONDS=$SECONDS
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_frame.xll target/xll/fixture_results.tsv tests/fixtures tests/data/uncertain_reference.tsv
echo "XLL harness seconds: $((SECONDS - XLL_SECONDS))"

step "R: build the package of r/ and run its testthat tests"
bash tools/r_test.sh

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
