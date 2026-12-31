#!/usr/bin/env bash
# Compare warm time to first byte using identical documents except for use.
set -euo pipefail
asset=$(realpath "${1:?supply the path to the local prototype HTML}")
cd "$(dirname "$0")/../../cwr-client"
tmp=$(mktemp -d)
trap 'if [[ -n ${pid:-} ]]; then kill "$pid" 2>/dev/null || true; fi; rm -rf "$tmp"' EXIT
cp -R hello prototype "$tmp/"
cp server.rbel.md "$tmp/on.rbel.md"
sed '/^(http\/server\/use http\/server\/timing)$/d' server.rbel.md >"$tmp/off.rbel.md"
host="$(cd ../rbel-http && pwd)"
cd "$tmp"
for mode in off on on off; do
  "$host"/target/release/rbel-http 18765 --resource prototype-html "$asset" \
    "$host"/http-server.rbel.md "$tmp/$mode.rbel.md" >"$tmp/log" 2>&1 &
  pid=$!
  sleep 1
  kill -0 "$pid"
  for route in home proto; do
    base=http://127.0.0.1:18765/
    n=55; keep=50
    if [[ $route == proto ]]; then base+=proto; n=12; keep=10; fi
    curl -fsS -D "$tmp/headers" -o "$tmp/body" "$base"
    if [[ $route == proto ]]; then cmp "$asset" "$tmp/body"; else printf 'Hello, world!' | cmp - "$tmp/body"; fi
    if [[ $mode == on ]]; then
      grep -qi '^server-timing:' "$tmp/headers"
    elif grep -qi '^server-timing:' "$tmp/headers"; then
      exit 1
    fi
    args=()
    for ((i=0; i<n; i++)); do args+=(-o /dev/null "$base"); done
    curl -fsS --max-time 10 -w '%{time_starttransfer}\n' "${args[@]}" | tail -n "$keep" >>"$tmp/$route.$mode"
  done
  kill "$pid"
  wait "$pid" || true
  pid=
done
for route in home proto; do
  for mode in off on; do
    LC_ALL=C sort -n "$tmp/$route.$mode" | awk -v mode="$mode" -v route="$route" '
      {samples[NR]=$1}
      END {if (NR!=(route=="home"?100:20)) exit 1
           printf "%s %s n=%d median=%.3f ms p95=%.3f ms\n", route, mode, NR, (samples[NR/2]+samples[NR/2+1])*500, samples[NR*95/100]*1000}'
  done
done
