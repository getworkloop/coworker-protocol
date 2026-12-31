#!/bin/bash
set -eu
cd "$(dirname "$0")"
root=${WLP:-$HOME/code/getworkloop/wlp-mono}
test "$(git -C "$root" rev-parse HEAD)" = 006e232e70ee68c894870c7fd7a4c21a4521dbe8 || { echo "Use the pinned BFDS checkout" >&2; exit 1; }
web=$root/apps/workloop-desktop/web
cache=${NPM_CACHE:-$HOME/Library/Caches/deno/npm/registry.npmjs.org}
out=${OUT:-../../tmp/cwp-browser}
mkdir -p "$out"
"${ESBUILD:-$cache/@esbuild/darwin-arm64/0.25.12/bin/esbuild}" client.tsx --bundle --format=esm --external:./browser.js --minify --jsx=automatic \
  --alias:~@="$root" --alias:ui="$web/ui" --alias:react="$cache/react/19.2.8" \
  --alias:react-dom="$cache/react-dom/19.2.8" --alias:scheduler="$cache/scheduler/0.27.0" \
  --outfile="$out/client.js"
static=$web/bfds/upstream/static
cat "$static/bfDsVariables.css" "$static/themes/light.css" "$static/bfDsStyle.css" layout.css > "$out/style.css"
cp index.html "$out/"
