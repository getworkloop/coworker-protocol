#!/usr/bin/env bash
set -euo pipefail
url=${1:?supply the full URL}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
printf 'Hello, world!' >"$tmp/expected"
for method in GET GET GET HEAD; do
  curl -fsS --http1.1 --max-time 10 -H 'Connection: close' --ignore-content-length \
    -X "$method" -D "$tmp/headers" -o "$tmp/body" "$url"
  tr -d '\r' <"$tmp/headers" >"$tmp/clean"
  grep -E '^HTTP/1\.[01] 200 ' "$tmp/clean"
  grep -ix 'content-type: text/plain; charset=utf-8' "$tmp/clean"
  grep -ix 'cache-control: no-store' "$tmp/clean"
  grep -ix 'content-length: 13' "$tmp/clean"
  if [[ ${2:-} == --server-timing ]]; then
    for phase in queue decode dispatch handler encode; do
      grep -Eix "server-timing: $phase;dur=[0-9]+[.][0-9]{3}" "$tmp/clean"
    done
  fi
  if [[ $method == HEAD ]]; then
    [[ ! -s $tmp/body ]]
  else
    cmp "$tmp/expected" "$tmp/body"
  fi
done
