#!/bin/sh
# Build the native project host using the same training documents as the CLI.
set -eu
log_host=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
bootstrap=$(CDPATH='' cd -- "$log_host/../../coworkers/rbel-bootstrap" && pwd)
target=$(rustc --print host-tuple)
output=${1:?expected output path}
work=$(mktemp -d "${TMPDIR:-/tmp}/rbel-log.XXXXXXXX")
# On macOS an EXIT trap can inherit the case block's log redirection.
# Keep the caller's stderr so diagnostics never feed back into build.log.
exec 3>&2
cleanup() {
    if [ "$?" -ne 0 ] && [ -f "$work/build.log" ]; then
        cat "$work/build.log" >&3
    fi
    rm -rf -- "$work"
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM
unset RBEL_AOT_DISABLE

build_runtime() {
    destination=$1
    shift
    # --target keeps profiling off the build scripts. Both passes must use
    # the same crate path, profile and code generation settings.
    # Pass one argument even when the profile path contains spaces.
    CARGO_ENCODED_RUSTFLAGS="${1:-}${2:-}" cargo build --locked --manifest-path "$log_host/Cargo.toml" \
        --target "$target" --target-dir "$work/target" \
        --config 'profile.dev.package.rbel-host.opt-level=3'
    cp "$work/target/$target/debug/rbel-log" "$destination"
}

case "$2" in
    --pgo)
        . "$bootstrap/pgo/train.sh"
        check_training_tools
        (export RBEL_BUILD_MODE=pgo; unset RBEL_PLANNER_STATS; train_native_runtime)
        build_runtime "$output" -C "profile-use=$work/merged.profdata"
        ;;
    --no-pgo) build_runtime "$output" ;;
    *) exit 2 ;;
esac >"$work/build.log" 2>&1
