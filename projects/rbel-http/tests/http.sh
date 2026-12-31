#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'kill "$pid" 2>/dev/null || true; rm -rf "$tmp"' EXIT
target/release/rbel-http 0 tests/count.rbel.md >"$tmp/address" &
pid=$!
for i in {1..100}; do
  if grep -q listening "$tmp/address"; then break; fi
  kill -0 "$pid"
  sleep .1
done
port=$(cut -d: -f2 "$tmp/address")
base=http://127.0.0.1:$port
request() { curl --noproxy '*' -fsS --max-time 2 "$@"; }
exec 3<>"/dev/tcp/127.0.0.1/$port"
printf 'GET / HTTP/1.1\r\nHost: ' >&3
[[ $(request "$base/one") == 'café GET /one!' ]]
request -I "$base/two" | grep -i '^content-length: 17'
[[ $(request "$base/three") == 'café GET /three!!!' ]]
printf "localhost\r\n\r\n" >&3
timeout 2 cat <&3 | grep -F "café GET /!!!!"
exec 3>&-
exec 4<>"/dev/tcp/127.0.0.1/$port"
printf "GET /abandoned HTTP/1.1\r\n" >&4
exec 4>&-
[[ $(request "$base/next") == "café GET /next!!!!!" ]]
[[ $(curl -sS -o /dev/null -w '%{http_code}' -X POST "$base/") == 405 ]]
[[ $(curl -sS -o /dev/null -w '%{http_code}' "$base/fail") == 500 ]]
[[ $(request "$base/recovered") == 'café GET /recovered!' ]]
kill -0 "$pid"
echo "Passed with PID $pid"
