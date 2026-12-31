#!/usr/bin/env bash
# Compare warm loopback GET time to first byte on an otherwise free dev port.
set -euo pipefail
cd "$(dirname "$0")/../../cwr-client"
tmp=$(mktemp -d)
trap 'if [[ -n ${pid:-} ]]; then kill "$pid" 2>/dev/null || true; fi; rm -rf "$tmp"' EXIT
for mode in off on on off; do
  flag=
  if [[ $mode == on ]]; then flag=--server-timing; fi
  ../rbel-http/target/release/rbel-http 18763 $flag ../rbel-http/http-server.rbel.md server.rbel.md >"$tmp/log" 2>&1 &
  pid=$!
  sleep 1
  kill -0 "$pid"
  base=http://127.0.0.1:18763/
  bash check.sh "$base" >/dev/null
  curl -fsS -D "$tmp/headers" -o /dev/null "$base"
  if [[ $mode == on ]]; then
    grep -i '^server-timing:' "$tmp/headers"
  elif grep -qi '^server-timing:' "$tmp/headers"; then
    exit 1
  fi
  args=()
  for i in {1..60}; do args+=(-o /dev/null "$base"); done
  curl -fsS --max-time 5 -w '%{time_starttransfer}\n' "${args[@]}" | tail -50 >>"$tmp/$mode"
  kill "$pid"
  wait "$pid" || true
  pid=
done
for mode in off on; do
  LC_ALL=C sort -n "$tmp/$mode" | awk -v mode="$mode" '
    NR==50 {lo=$1} NR==51 {median=(lo+$1)*500} NR==95 {p95=$1*1000}
    END {if (NR!=100) exit 1; printf "%s n=%d median=%.3f ms p95=%.3f ms\n", mode, NR, median, p95}'
done
