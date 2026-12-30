#!/bin/sh
set -eu
umask 077
cd "$(dirname "$0")"
: "${RBEL_WASM:?absolute path to embedded RBel WASM}"
: "${MODEL:?absolute path to local Qwen3 1.7B GGUF}"
archive=${ARCHIVE:-"$HOME/Downloads/mesh-interop-dev-kit.zip"}
work=$(mktemp -d "${TMPDIR:-/tmp}/mesh-demo.XXXXXXXX")
echo "Private run directory $work" >&2
cp -R appliance.py demo.py stage.py sign.ts compile.cjs local_chain.py "$work"
cp ../mesh-auth/mesh.ts "$work/mesh.ts"
export BRIDGE="$(cd ../../areas/cwr/graph-server/mesh && pwd)/bridge.ts"
cd "$work"
python stage.py "$archive"
ln -s "${NODE_MODULES:?absolute path to npm node_modules}" node_modules
node compile.cjs
python demo.py "$MODEL" "$work"
