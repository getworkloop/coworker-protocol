#!/bin/sh
set -eu
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
output=${RBEL_WASM:-"$HOME/.cache/rbel/rbel-typescript.wasm"}
mkdir -p "$(dirname -- "$output")"
sh "$here/../../../../coworkers/rbel-bootstrap/build.sh" "$output" --target wasm32-wasip1 --cfg rbel_wasm_embed
