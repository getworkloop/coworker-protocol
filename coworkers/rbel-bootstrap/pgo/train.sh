# Sourced by build.sh for its native profile-guided release.
check_training_tools() {
    rust_sysroot=$(rustc --print sysroot)
    rust_host=$(rustc --print host-tuple)
    profdata="$rust_sysroot/lib/rustlib/$rust_host/bin/llvm-profdata"
    if [ ! -x "$profdata" ]; then
        echo "build.sh: missing $profdata; use the repository's .#pgo development shell" >&2
        exit 1
    fi
    (
        cd "$bootstrap/pgo"
        if command -v sha256sum >/dev/null 2>&1; then
            sha256sum -c SHA256SUMS
        else
            shasum -a 256 -c SHA256SUMS
        fi
    )
}

train_native_runtime() {
    mkdir "$work/raw"
    build_runtime "$work/instrumented" -C profile-generate
    for pass in 1 2 3; do
        for fixture in training-zero-nano training; do
            prefix="$fixture-$pass"
            # LLVM interprets percent escapes in its output template. Keep
            # the user-selected directory in the working directory instead.
            (
                cd "$work/raw"
                LLVM_PROFILE_FILE="$prefix-%m-%p.profraw" "$work/instrumented" \
                    --benchmark "$bootstrap/pgo/$fixture.rbel.md" >/dev/null
            )
            # The LLVM runtime can report an I/O error while the program exits 0.
            for profile in "$work/raw/$prefix"-*.profraw; do
                if [ ! -s "$profile" ]; then
                    echo "build.sh: missing or empty profile for $fixture, pass $pass" >&2
                    exit 1
                fi
            done
        done
    done
    # Text examples use ordinary project-relative paths. Resolve them through
    # the private training directory while keeping LLVM's profile path relative.
    repo=$(CDPATH='' cd -- "$bootstrap/../.." && pwd)
    ln -s "$repo/areas" "$work/raw/areas"
    for name in text small-read json; do
        case "$name" in
            text) fixture="$bootstrap/pgo/training-text.rbel.md" ;;
            small-read) fixture="$repo/areas/rbel/benchmark-read-text-1ms.rbel.md" ;;
            json) fixture="$repo/areas/rbel/benchmark-json-decode.rbel.md" ;;
        esac
        prefix="text-$name"
        (
            cd "$work/raw"
            LLVM_PROFILE_FILE="$prefix-%m-%p.profraw" "$work/instrumented" --benchmark "$fixture" >/dev/null
        )
        for profile in "$work/raw/$prefix"-*.profraw; do
            if [ ! -s "$profile" ]; then
                echo "build.sh: missing or empty profile for $name" >&2
                exit 1
            fi
        done
    done
    "$profdata" merge --failure-mode=any -o "$work/merged.profdata" "$work/raw/"*.profraw
}
