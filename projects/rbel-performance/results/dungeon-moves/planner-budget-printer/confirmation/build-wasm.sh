#!/bin/sh
set -eu

output=$1
shift
bootstrap=/tmp/rbel-planner-declines/source/coworkers/rbel-bootstrap
work=$(mktemp -d "${TMPDIR:-/tmp}/rbel-images.XXXXXXXX")
cleanup() {
    rm -f -- "$work/builder" "$work/router.rbs" "$work/library.rbs" "$work/eval.rbs" "$work/repl.rbs" "$work/compiled.rs"
    rmdir -- "$work"
}
trap cleanup EXIT

if ! command -v python3 >/dev/null 2>&1 || ! python3 -I "$bootstrap/compile_bel.py" "$work/compiled.rs"; then
    cat > "$work/compiled.rs" <<'RUST'
const LITERALS: usize = 0;
const NATIVE: &[Entry] = &[];
#[cfg(test)] const PLANNER_DECLINE_TEST_HELPERS: &[(&str, PublicLowerer)] = &[];
const PUBLIC_PLAN: Option<PublicLowerer> = None;
const PUBLIC_REGION: Option<PublicLowerer> = None;
const PUBLIC_LIBRARY: &[&str] = &[];
RUST
fi
RBEL_STARTUP_IMAGES="$work" rustc --edition=2021 -O --cfg rbel_startup_builder --cfg rbel_compile_builder -A dead_code -A unused_imports \
    "$bootstrap/bootstrap.rs" -o "$work/builder"
"$work/builder" "$work"
RBEL_STARTUP_IMAGES="$work" rustc --edition=2021 -O --cfg rbel_startup_images \
    "$bootstrap/bootstrap.rs" -o "$output" "$@"

RBEL_STARTUP_IMAGES="$work" rustc --edition=2021 -O --cfg rbel_startup_images --target wasm32-wasip1 "$bootstrap/bootstrap.rs" -o /tmp/rbel-planner-declines/rbel.wasm
