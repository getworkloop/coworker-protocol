#!/bin/sh
set -eu

output=$1
shift
bootstrap=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
native_pgo=false
for argument do
    if [ "$argument" = --native-pgo ]; then
        if [ "$#" -ne 1 ]; then
            echo 'usage: build.sh OUTPUT --native-pgo' >&2
            exit 2
        fi
        native_pgo=true
    fi
done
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
const CANONICAL_PRS_IMAGE_SOURCES: bool = false;
const CANONICAL_SIMPLE_FN_SOURCE: bool = false;
const LITERALS: usize = 0;
const NATIVE: &[Entry] = &[];
const OPTIONAL_NATIVE: &[Entry] = &[];
const MACRO_NATIVE: &[Entry] = &[];
const EXACT_NATIVE: &[&str] = &[];
#[cfg(test)] const PLANNER_DECLINE_TEST_HELPERS: &[(&str, PublicLowerer)] = &[];
const PUBLIC_PLAN: Option<PublicLowerer> = None;
const PUBLIC_REGION: Option<PublicLowerer> = None;
const PUBLIC_LIBRARY: &[&str] = &[];
RUST
fi
RBEL_STARTUP_IMAGES="$work" rustc --edition=2021 -O --cfg rbel_startup_builder --cfg rbel_compile_builder -A dead_code -A unused_imports \
    "$bootstrap/bootstrap.rs" -o "$work/builder"
"$work/builder" "$work"
build_runtime() {
    runtime_output=$1
    shift
    RBEL_STARTUP_IMAGES="$work" rustc --edition=2021 -O --cfg rbel_startup_images \
        "$bootstrap/bootstrap.rs" -o "$runtime_output" "$@"
}
if "$native_pgo"; then
    train_native_runtime
    build_runtime "$work/guided" -C "profile-use=$work/merged.profdata" -Cllvm-args=-pgo-warn-missing-function
    mv -f -- "$work/guided" "$output"
else
    build_runtime "$output" "$@"
fi
