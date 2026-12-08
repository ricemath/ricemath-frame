#!/usr/bin/env bash
set -euo pipefail
cd "$1"
git ls-files | awk -F/ '{for(i=1;i<=NF;i++) if($i ~ /^pyrm/ && $i !~ /^pyrmath/){p=$1; for(j=2;j<=i;j++) p=p"/"$j; print p; break}}' | sort -u | while read -r p; do d=$(dirname "$p"); b=$(basename "$p"); git mv "$p" "$d/pyrmath${b#pyrm}"; done
git grep -l -I -E 'pyrm|PYRM' -- . ':!.git-msg' | xargs -r perl -pi -e 's/pyrm(?!ath)(?=[a-z0-9_])/pyrmath/g; s/PYRM(?!ATH)(?=[A-Z0-9_])/PYRMATH/g'
