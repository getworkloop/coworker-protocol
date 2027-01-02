#!/bin/sh
# Publish either native build at the same path, outside Cargo's own artifacts.
set -eu
cd "$(dirname "$0")"
case "$#:${1-}" in
    0:|1:--pgo) exec python3 -I pgo/build.py ;;
    1:--no-pgo) ;;
    *) echo "Usage: ./build.sh [--pgo|--no-pgo]" >&2; exit 2 ;;
esac

# The plain build needs no LLVM training tools. Stage it next to the final
# executable so a failed build cannot replace the last successful release.
mkdir -p target/bin
work=$(mktemp -d target/bin/plain.XXXXXXXX)
trap 'rm -rf -- "$work"' EXIT
trap 'exit 1' HUP INT TERM
cargo build --release --locked --bin rbel-http --target-dir "$work"
mv -f "$work/release/rbel-http" target/bin/rbel-http
