#!/bin/sh
set -eu
trial=$(dirname "$0")
scratch=$(dirname "$trial")
stock="$scratch/repl-output-stages/fixed-q-on-merged-p/base-source"
case "$1" in
native)
    cd "$trial/source"
    sh coworkers/rbel-bootstrap/build.sh "$trial/tests-native" --test > "$trial/native-build.log" 2>&1
    for mode in enabled disabled; do
        for filter in cloned_scope_preserves global_symbol_cache image_rebuilds_templates; do
            if [ "$mode" = enabled ]; then
                "$trial/tests-native" "$filter" --test-threads=1
            else
                RBEL_AOT_DISABLE=1 "$trial/tests-native" "$filter" --test-threads=1
            fi
        done > "$trial/native-focused-$mode.log" 2>&1
    done
    "$trial/tests-native" > "$trial/native-full.log" 2>&1
    ;;
wasi)
    cd "$trial/source"
    sh coworkers/rbel-bootstrap/build.sh "$trial/tests-wasi.wasm" --test --target wasm32-wasip1 > "$trial/wasi-build.log" 2>&1
    for mode in enabled disabled; do
        for filter in cloned_scope_preserves global_symbol_cache image_rebuilds_templates compiled_repl_fields compiled_identity_prefix; do
            if [ "$mode" = enabled ]; then
                wasmtime run --dir . "$trial/tests-wasi.wasm" "$filter" --test-threads=1
            else
                wasmtime run --dir . --env RBEL_AOT_DISABLE=1 "$trial/tests-wasi.wasm" "$filter" --test-threads=1
            fi
        done > "$trial/wasi-$mode.log" 2>&1
    done
    ;;
wider)
    ln -s "$trial/base" "$scratch/t-main93-base"
    ln -s "$trial/variant" "$scratch/t-main93-variant"
    cd "$stock"
    python3 "$scratch/paired-documents-follow-on.py" t-main93-variant t-main93-base
    ;;
launcher)
    cd "$trial/source"
    python3 areas/performance/projects/rbel-performance/results/dungeon-moves/fixed-private-quasiquote/launcher/startup.py \
        "$stock" "$trial/source" "$trial/launcher"
    ;;
*)
    exit 2
    ;;
esac
