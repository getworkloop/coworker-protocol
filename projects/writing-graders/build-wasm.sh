#!/bin/sh
set -eu
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
repo=$(CDPATH='' cd -- "$here/../.." && pwd)
output=${VOICE_RBEL_WASM:-"$HOME/.cache/rbel/rbel-python-bridge.wasm"}
RBEL_WASM="$output" sh "$repo/areas/rbel/python-integration/build-wasm.sh"
