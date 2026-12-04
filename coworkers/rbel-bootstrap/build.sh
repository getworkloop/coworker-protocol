#!/bin/sh
set -eu

output=$1
shift
bootstrap=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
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
const OPTIONAL_NATIVE: &[Entry] = &[];
const MACRO_NATIVE: &[Entry] = &[];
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
