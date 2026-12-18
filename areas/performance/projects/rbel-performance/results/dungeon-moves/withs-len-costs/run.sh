#!/bin/sh
set -eu
binary=$1
output=$2
folder=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
mkdir -p "$output"
for sample in 1 2 3 4 5; do
    "$binary" --benchmark "$folder/components.rbel.md" > "$output/sample-$sample.txt" 2>&1
done
