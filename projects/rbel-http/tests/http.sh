#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $# == 0 ]]; then
  bash tests/http.sh off
  bash tests/http.sh on
  exit
fi
tmp=$(mktemp -d)
binary=${RBEL_HTTP_BIN:-target/release/rbel-http}
program=tests/count.rbel.md
if [[ $1 == off ]]; then
  sed '/^(http\/server\/use http\/server\/timing)$/d' "$program" >"$tmp/off.rbel.md"
  program="$tmp/off.rbel.md"
fi
trap 'kill "$pid" 2>/dev/null || true; rm -rf "$tmp"' EXIT
printf '<p>café</p>\n' >"$tmp/page.html"
"$binary" 0 --resource test-page "$tmp/page.html" \
  http-server.rbel.md "$program" >"$tmp/address" &
pid=$!
for i in {1..100}; do
  if grep -q listening "$tmp/address"; then break; fi
  kill -0 "$pid"
  sleep .1
done
port=$(cut -d: -f2 "$tmp/address")
base=http://127.0.0.1:$port
request() { curl --noproxy '*' -fsS --max-time 2 "$@"; }
check_timing() {
  tr -d '\r' <"$tmp/headers" | awk -v mode="$1" -v handler="$2" -v nested="${3:-0}" '
    tolower($1) == "server-timing:" {
      if (NF != 2 || $2 !~ /^(queue|decode|dispatch|handler|encode|inner-1|outer);dur=[0-9]+\.[0-9][0-9][0-9]$/) bad=1
      split($2, pair, ";dur=")
      if (++seen[pair[1]] > 1) bad=1
      duration[pair[1]]=pair[2]+0
      n++
    }
    END {
      if (bad) exit 1
      if (mode == "off") exit (n != 0)
      if (n != 4+handler+2*nested || seen["handler"]+0 != handler) exit 1
      if (seen["inner-1"]+0 != nested || seen["outer"]+0 != nested) exit 1
      if (nested && (duration["handler"] < duration["outer"] || duration["outer"] < duration["inner-1"])) exit 1
      if (handler && duration["dispatch"] < duration["handler"]) exit 1
    }'
}
exec 3<>"/dev/tcp/127.0.0.1/$port"
printf 'GET / HTTP/1.1\r\nHost: ' >&3
[[ $(request "$base/one") == 'café GET /one!' ]]
request -I "$base/two" >"$tmp/headers"
grep -i '^content-length: 17' "$tmp/headers"
check_timing "$1" 1
[[ $(request "$base/three") == 'café GET /three!!!' ]]
printf "localhost\r\n\r\n" >&3
timeout 2 cat <&3 | grep -F "café GET /!!!!"
exec 3>&-
exec 4<>"/dev/tcp/127.0.0.1/$port"
printf "GET /abandoned HTTP/1.1\r\n" >&4
exec 4>&-
[[ $(request "$base/next") == "café GET /next!!!!!" ]]
check_page() {
  request -D "$tmp/headers" -o "$tmp/body" "$base/page"
  grep -i '^content-type: text/html; charset=utf-8' "$tmp/headers"
  cmp "$tmp/page.html" "$tmp/body"
}
check_page
printf '<p>updated</p>' >"$tmp/page.html"
check_page
[[ $(curl -sS -o /dev/null -w '%{http_code}' -X POST "$base/") == 404 ]]
[[ $(request -D "$tmp/headers" "$base/nested") == nested ]]
check_timing "$1" 1 1
[[ $(request -D "$tmp/headers" "$base/skip") == before ]]
check_timing off 0
[[ $(curl -sS -D "$tmp/headers" -o /dev/null -w '%{http_code}' "$base/fail") == 500 ]]
check_timing off 0
# Request errors leave the shared application's visit counter intact.
[[ $(request "$base/recovered") == 'café GET /recovered!!!!!!' ]]
check_page
[[ $(request "$base/messages?x=1") == 'café GET /messages!!!!!!!' ]]
[[ $(request -D "$tmp/headers" --data-binary 'hello "world"' "$base/messages?x=1") == 'AB:x=1:hello "world"' ]]
grep -i '^HTTP/1.1 201 ' "$tmp/headers"
grep -i '^content-type: text/html; charset=utf-8' "$tmp/headers"
[[ $(request -D "$tmp/headers" -X PATCH "$base/messages") == accepted ]]
grep -i '^HTTP/1.1 202 ' "$tmp/headers"
grep -i '^content-type: application/octet-stream' "$tmp/headers"
grep -i '^x-trace: AB' "$tmp/headers"
if grep -qi "^cache-control:" "$tmp/headers"; then exit 1; fi
check_timing "$1" 1
[[ $(curl -sS -D "$tmp/headers" -o "$tmp/blocked" -w '%{http_code}' "$base/blocked") == 403 ]]
check_timing "$1" 0
[[ $(cat "$tmp/blocked") == blocked ]]
[[ $(curl -sS -D "$tmp/headers" -o /dev/null -w '%{http_code}' "$base/missing") == 404 ]]
check_timing "$1" 0
request -D "$tmp/headers" -o /dev/null "$base/page"
check_timing "$1" 1
[[ $(request --data-binary '🌐 "x"' "$base/messages?q=%22") == 'AB:q=%22:🌐 "x"' ]]
[[ $(curl -sS -D "$tmp/headers" -o /dev/null -w '%{http_code}' "$base/bad-body") == 500 ]]
check_timing off 0
[[ $(request "$base/recovered") == 'café GET /recovered!!!!!!!!' ]]
kill -0 "$pid"
echo "Passed with PID $pid"
if timeout 3 "$binary" 1 http-server.rbel.md tests/count.rbel.md 2>"$tmp/error"; then
  exit 1
fi
grep -F 'denied operation: http/listen' "$tmp/error"
