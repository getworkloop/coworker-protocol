#!/bin/sh
set -eu
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
repo=$(CDPATH='' cd -- "$here/../../.." && pwd)
output=${RBEL_WASM:-"$HOME/.cache/rbel/rbel-python-bridge.wasm"}
mkdir -p "$(dirname -- "$output")"
sh "$repo/coworkers/rbel-bootstrap/build.sh" "$output" --target wasm32-wasip1 --cfg rbel_wasm_embed \
  -C link-arg=--export=rbel_alloc -C link-arg=--export=rbel_free \
  -C link-arg=--export=rbel_eval -C link-arg=--export=rbel_eval_documents -C link-arg=--export=rbel_eval_documents_text \
  -C link-arg=--export=rbel_eval_text -C link-arg=--export=rbel_enable_reuse \
  -C link-arg=--export=rbel_set_execution_mode -C link-arg=--export=rbel_get_execution_mode \
  -C link-arg=--export=spike_host_set_execution_mode \
  -C link-arg=--export=spike_host_new -C link-arg=--export=spike_host_free \
  -C link-arg=--export=spike_host_eval -C link-arg=--export=spike_host_resume \
  -C link-arg=--export=spike_primitive_host_new -C link-arg=--export=spike_host_pending \
  -C link-arg=--export=spike_host_resume_error -C link-arg=--export=spike_host_take_output \
  -C link-arg=--export=spike_host_request_id -C link-arg=--export=spike_host_resume_checked \
  -C link-arg=--export=spike_host_resume_error_checked
printf 'Built %s\n' "$output"
