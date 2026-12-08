#!/bin/sh
set -eu
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
repo=$(CDPATH='' cd -- "$here/../../.." && pwd)
output=${RBEL_WASM:-"$HOME/.cache/rbel/rbel-python-bridge.wasm"}
mkdir -p "$(dirname -- "$output")"
sh "$repo/coworkers/rbel-bootstrap/build.sh" "$output" --target wasm32-wasip1 --cfg rbel_wasm_embed -C link-arg=--export=rbel_alloc -C link-arg=--export=rbel_free -C link-arg=--export=rbel_eval -C link-arg=--export=rbel_eval_documents -C link-arg=--export=spike_host_new -C link-arg=--export=spike_host_free -C link-arg=--export=spike_host_eval -C link-arg=--export=spike_host_resume -C link-arg=--export=spike_primitive_host_new
printf 'Built %s\n' "$output"
