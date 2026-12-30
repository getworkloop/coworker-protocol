#!/bin/bash
set -eu
cd "$(dirname "$0")/../.."
bash projects/metal/web/build.sh
logs=$(mktemp -d "$PWD/tmp/check.XXXXXXXX")
echo "Server transcripts in $logs"
pids=()
cleanup() {
  for pid in "${pids[@]}"; do kill "$pid" 2>/dev/null || true; done
}
trap cleanup EXIT
for port in 19276 19280 19284 19288; do
  pack=metal
  if [ "$port" = 19288 ]; then pack=tasks; fi
  PORT=$port projects/metal/run.sh "$pack" >"$logs/$port" 2>&1 &
  pids+=("$!")
done
for i in 0 1 2 3; do
  port=$((19276+4*i))
  until grep -q "http://127.0.0.1:$port" "$logs/$port"; do
    kill -0 "${pids[i]}" || { cat "$logs/$port"; exit 1; }
    sleep 1
  done
done
node projects/metal/check.mjs
