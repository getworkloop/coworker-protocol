#!/bin/sh
# Use a fresh temporary checkout, or pass a clean local archive directory.
set -eu
cd "$(dirname "$0")"
rev=4f8b5846457a019e6125d45a8cf931eed0eaed97
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if [ "$#" -eq 0 ]; then
    curl -fLsS "https://codeload.github.com/isographlabs/isograph/tar.gz/$rev" -o "$work/i2.tar.gz"
    tar -xzf "$work/i2.tar.gz" --strip-components 1 -C "$work"
else
    git -C "$1" archive "$rev" > "$work/i2.tar"
    tar -xf "$work/i2.tar" -C "$work"
fi
patch -d "$work" -p1 < compiler.patch
cp rbel.rs "$work/crates/typescript_artifacts/src/"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
export CARGO_PROFILE_DEV_DEBUG=0
(cd "$work" && cargo build --locked -p isograph_test_plugin_cli)
