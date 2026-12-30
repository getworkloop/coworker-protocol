#!/bin/sh
# Build a separate child-only module. The ordinary embedding owns its memory.
set -eu
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
output=${RBEL_SANDBOX_WASM:-"$HOME/.cache/rbel/rbel-sandbox.wasm"}
mkdir -p "$(dirname -- "$output")"
sh "$here/../../../../coworkers/rbel-bootstrap/build.sh" "$output" \
    --target wasm32-wasip1 --cfg rbel_wasm_embed --cfg rbel_sandbox_memory \
    -C link-arg=--import-memory -C link-arg=--export-memory \
    -C link-arg=--initial-memory=8388608
