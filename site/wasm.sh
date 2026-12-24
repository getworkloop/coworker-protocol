#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
mkdir -p infra/cloudflare/public/_rbel
sh coworkers/rbel-bootstrap/build.sh "$PWD/infra/cloudflare/public/_rbel/rbel.wasm" --target wasm32-wasip1 --cfg rbel_wasm_embed -C link-arg=--export=rbel_alloc -C link-arg=--export=rbel_free -C link-arg=--export=rbel_document_repl_init -C link-arg=--export=rbel_document_repl_submit -C link-arg=--export=rbel_document_repl_texts -C link-arg=--export=rbel_enable_text_sources
