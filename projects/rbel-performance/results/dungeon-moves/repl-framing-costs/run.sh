#!/bin/sh
# Run only when the shared serial measurement slot is available.
set -eu
binary=$1
output=$2
fixture=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)/components.rbel.md
mkdir -p "$output"
for sample in 1 2 3 4 5; do
    "$binary" --benchmark "$fixture" > "$output/sample-$sample.txt" 2>&1
done
