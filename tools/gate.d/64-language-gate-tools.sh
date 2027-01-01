# The language gate scripts stop when their tool is missing, and no script prints a skipped check.
# Each script runs with a PATH that holds only bash, dirname and readlink: the tool check must fail first.
lang_bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$lang_bin"
for lang_prog in bash dirname readlink; do
  ln -sf "$(command -v "$lang_prog")" "$lang_bin/$lang_prog"
done

lang_red=0
for lang_case in kotlin:kotlinc php:php swift:swift vb:dotnet; do
  lang_dir=${lang_case%%:*}
  lang_tool=${lang_case#*:}
  lang_status=0
  lang_out=$(PATH="$lang_bin" bash "$PWD/$lang_dir/gate.sh" 2>&1) || lang_status=$?
  if [ "$lang_status" -ne 1 ]; then
    echo "language gate tools: $lang_dir/gate.sh ends with status $lang_status, not 1" >&2
    lang_red=1
  fi
  if ! printf '%s\n' "$lang_out" | grep -qxF "MISSING TOOL: $lang_tool"; then
    echo "language gate tools: $lang_dir/gate.sh does not name MISSING TOOL: $lang_tool" >&2
    lang_red=1
  fi
done

if grep -l "S[K]IPPED" kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh >/dev/null; then
  echo "language gate tools: a language gate script still has a skipped check" >&2
  lang_red=1
fi

if [ "$lang_red" -ne 0 ]; then
  exit 1
fi
echo "language gate tools: four scripts stop on a missing tool"
