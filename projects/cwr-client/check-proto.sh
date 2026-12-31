#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
base=${1:?supply the base URL without a trailing slash}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
bash check.sh "$base/" --server-timing
for method in GET HEAD GET; do
  curl -fsS --http1.1 --max-time 15 -H 'Connection: close' --ignore-content-length \
    -X "$method" -D "$tmp/headers" -o "$tmp/body" "$base/proto"
  tr -d '\r' <"$tmp/headers" >"$tmp/clean"
  grep -E '^HTTP/1\.[01] 200 ' "$tmp/clean"
  grep -ix 'content-type: text/html; charset=utf-8' "$tmp/clean"
  grep -ix 'cache-control: no-store' "$tmp/clean"
  grep -ix 'content-length: 443419' "$tmp/clean"
  for phase in queue decode dispatch handler prototype encode; do
    grep -Eix "server-timing: $phase;dur=[0-9]+[.][0-9]{3}" "$tmp/clean"
  done
  if [[ $method == HEAD ]]; then
    [[ ! -s $tmp/body ]]
  else
    [[ $(wc -c <"$tmp/body") -eq 443419 ]]
    [[ $(shasum -a 256 "$tmp/body" | cut -d' ' -f1) == 07657dc6974028a817875625b6296eb90211d0bf52007c1b3b27fcd21a1d32fc ]]
  fi
done
curl -fsSI "$base/" >"$tmp/home"
if grep -qi '^server-timing: prototype;' "$tmp/home"; then exit 1; fi
