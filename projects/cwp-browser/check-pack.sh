#!/bin/bash
# Run from the repository root after build.sh. No graph or network service is required.
set -euo pipefail
pack=resources/packs/bfds
page=$(mktemp)
trap 'rm -f "$page"' EXIT
"${RBEL:-coworkers/bin/rbel}" --resource "$(cat "$pack/test-resource")" "$pack/pack.rbel.md" \
  --eval-with projects/workloop/app.rbel.md '(workloop/json (workloop/root nil nil t nil))' |
  python3 -c 'import json,sys; json.dump(json.loads(json.load(sys.stdin)),sys.stdout)' >"$page"
deno run --cached-only -A projects/cwp-browser/check.mjs "" "$page" "" --workloop
