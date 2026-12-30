#!/bin/sh
set -eu
cd "$(dirname "$0")/../../../.."
planning=projects/teamworkloop/i2/planning
python3 projects/teamworkloop/i2/generate.py --check
cargo build --locked --manifest-path projects/rbel-log/Cargo.toml
host=${CARGO_TARGET_DIR:-projects/rbel-log/target}/debug/rbel-log
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

for phase in committed recovered; do
    output=$("$host" "$work/team.sqlite" "$planning/acceptance.rbel.md")
    printf '%s\n' "$output"
    test "$output" = "$phase"
done
