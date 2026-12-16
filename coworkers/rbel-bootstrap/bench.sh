#!/bin/sh
set -eu
unset RBEL_PLANNER_STATS

cd "$(dirname "$0")/../.."
runner=$(awk '
    /^```sh benchmark-runner$/ { blocks++; in_block = 1; next }
    in_block && /^```$/ { in_block = 0; next }
    in_block { print }
    END { if (blocks != 1 || in_block) exit 1 }
' areas/rbel/benchmark.rbel.md) || {
    printf '%s\n' 'Could not extract benchmark runner from areas/rbel/benchmark.rbel.md' >&2
    exit 1
}
exec sh -c "$runner" bench.sh "$@"
