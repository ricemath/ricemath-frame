#!/usr/bin/env bash
# Build and test the COBOL binding. Run from anywhere, after the release build of capi.
# Offline. Output goes to target/cobol.
set -euo pipefail
cd "$(dirname "$0")/.."
out=target/cobol
lib=target/release
proto=cobol/include/callproto.h
mkdir -p "$out"
# -fno-gen-c-decl-static-call plus callproto.h: without a prototype, cobc
# promotes COMP-1 to double and the float functions see a zero.
cobc_flags=(-free -fstatic-call -fno-gen-c-decl-static-call -I cobol/copybooks)
cobc_flags+=(-A -include -A "$proto")

build() { # build NAME SOURCE...
  local name=$1
  shift
  local cob=() cfiles=() src
  for src in "$@"; do
    case "$src" in
      *.c) cfiles+=("$src") ;;
      *) cob+=("$src") ;;
    esac
  done
  # The C helpers stay a separate translation unit: their definitions return
  # void, while cobc assigns every CALL and needs an int prototype.
  cobc -c "${cobc_flags[@]}" -o "$out/$name.o" "${cob[@]}"
  if [ ${#cfiles[@]} -eq 0 ]; then
    cobc -x -o "$out/$name" "$out/$name.o" \
      -L "$lib" -l:libricemath_frame_capi.a -ldl -lpthread -lm
  else
    cc -std=c99 -c "${cfiles[@]}" -o "$out/$name-c.o"
    cobc -x -o "$out/$name" "$out/$name.o" "$out/$name-c.o" \
      -L "$lib" -l:libricemath_frame_capi.a -ldl -lpthread -lm
  fi
}

python3 -I cobol/tests/gen_tests.py "$out"

build replay "$out/replay.cob" cobol/tests/rows.c
"$out/replay" tests/fixtures/values.tsv
build replay_f32 "$out/replay_f32.cob" cobol/tests/rows.c
"$out/replay_f32" tests/fixtures/values_f32.tsv

build calls "$out/calls.cob" cobol/tests/rows.c
cc -std=c99 -Wall -Wextra -Werror -I capi/include "$out/calls.c" cobol/tests/rows.c \
  "$lib/libricemath_frame_capi.a" -ldl -lpthread -lm -o "$out/calls-c"
"$out/calls" > "$out/calls.cobol.txt"
"$out/calls-c" > "$out/calls.c.txt"
cmp "$out/calls.cobol.txt" "$out/calls.c.txt"

# The example of cobol/README.md, with the static and the shared library.
build beam cobol/examples/beam.cob
cobc -x "${cobc_flags[@]}" -o "$out/beam-shared" cobol/examples/beam.cob \
  -L "$lib" -lricemath_frame_capi
awk '
  $0 == "<!-- expected output of cobol/examples/beam.cob -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' cobol/README.md > "$out/beam.expected"
test -s "$out/beam.expected"
"$out/beam" | diff "$out/beam.expected" -
LD_LIBRARY_PATH="$lib" "$out/beam-shared" | diff "$out/beam.expected" -
