#!/bin/sh
set -eu

usage() {
    echo 'usage: build.sh OUTPUT [--pgo|--no-pgo] or build.sh OUTPUT RUSTC_FLAGS...' >&2
    exit 2
}
[ "$#" -gt 0 ] || usage
output=$1
shift
bootstrap=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
# Extra rustc flags (tests, libraries, cross targets) skip PGO.
native_pgo=false
if [ "$#" -eq 0 ]; then
    native_pgo=true
else
    case "$1" in
        --pgo) [ "$#" -eq 1 ] || usage; native_pgo=true; shift ;;
        --no-pgo) [ "$#" -eq 1 ] || usage; shift ;;
    esac
fi
# Match the Cargo default for native Rust libraries, including CWR's rlib.
# The embedding also uses the queue for disposable sandbox calls.
if [ "${RBEL_SCHEDULING:-1}" != 0 ]; then
    case " $* " in
        *" --cfg rbel_wasm_embed "*) set -- "$@" --cfg 'feature="scheduling"' ;;
        *" --target wasm"*|*" --target=wasm"*) ;;
        *" --crate-type lib "*|*" --crate-type=lib "*|*" --crate-type rlib "*|*" --crate-type=rlib "*)
            set -- "$@" --cfg 'feature="scheduling"' ;;
    esac
fi
if "$native_pgo"; then
    . "$bootstrap/pgo/train.sh"
    check_training_tools
    unset RBEL_AOT_DISABLE
    if [ -z "$output" ] || [ -d "$output" ]; then
        echo 'build.sh: expected a native executable output path' >&2
        exit 2
    fi
    # Stage beside the destination so publishing the completed release is atomic.
    work_parent=$(CDPATH='' cd -- "$(dirname -- "$output")" && pwd -P)
else
    work_parent=${TMPDIR:-/tmp}
fi
work=$(mktemp -d "$work_parent/rbel-images.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT
trap 'exit 1' HUP INT TERM

if ! command -v python3 >/dev/null 2>&1 || ! python3 -I "$bootstrap/compile_bel.py" "$work/compiled.rs"; then
    if "$native_pgo"; then
        echo 'build.sh: native PGO requires successful Bel compilation with Python 3' >&2
        exit 1
    fi
    cat > "$work/compiled.rs" <<'RUST'
#[cfg(rbel_startup_images)] const PRIVATE_PREDICATE: Option<(Native, Native)> = None;
const CANONICAL_PRS_IMAGE_SOURCES: bool = false;
const CANONICAL_SIMPLE_FN_SOURCE: bool = false;
const LITERALS: usize = 0;
const NATIVE: &[Entry] = &[];
const OPTIONAL_NATIVE: &[Entry] = &[];
const MACRO_NATIVE: &[Entry] = &[];
#[cfg(test)] const PLANNER_DECLINE_TEST_HELPERS: &[(&str, PublicLowerer)] = &[];
#[cfg(rbel_startup_images)] const HANDOFF: Option<handoff::Entries> = None;
const PUBLIC_PLAN: Option<PublicLowerer> = None;
const PUBLIC_REGION: Option<PublicLowerer> = None;
const PUBLIC_LIBRARY: &[&str] = &[];
const PRIVATE_READS: &[(Native, PublicLowerer)] = &[];
RUST
fi
build_images() {
    if [ -n "${RBEL_IMAGE_CACHE:-}" ] && command -v python3 >/dev/null 2>&1; then
        python3 -I "$bootstrap/cache_images.py" "$RBEL_IMAGE_CACHE" "$work" "$@"
    else
        RBEL_STARTUP_IMAGES="$work" rustc "$@" "$bootstrap/bootstrap.rs" -o "$work/builder"
        "$work/builder" "$work"
    fi
}
build_images --edition=2021 -O --cfg rbel_startup_builder --cfg rbel_compile_builder -A dead_code -A unused_imports
build_runtime() {
    runtime_output=$1
    shift
    if "$native_pgo"; then
        RBEL_STARTUP_IMAGES="$work" rustc --edition=2021 -O -C codegen-units=1 -C lto=fat --cfg rbel_startup_images \
            "$bootstrap/bootstrap.rs" -o "$runtime_output" "$@"
    else
        RBEL_STARTUP_IMAGES="$work" rustc --edition=2021 -O --cfg rbel_startup_images \
            "$bootstrap/bootstrap.rs" -o "$runtime_output" "$@"
    fi
}
if "$native_pgo"; then
    # Train the shared binary identically regardless of which mode populated the cache.
    (
        unset RBEL_PLANNER_STATS
        export RBEL_BUILD_MODE=pgo
        train_native_runtime
    )
    build_runtime "$work/guided" -C "profile-use=$work/merged.profdata" -Cllvm-args=-pgo-warn-missing-function
    mv -f -- "$work/guided" "$output"
else
    build_runtime "$output" "$@"
fi
