#!/bin/sh
set -eu
# Cargo can use a shared deps directory or per-crate output directories.
lib=tmp/db-target/debug
for dir in "$lib"/deps "$lib"/build/*/*/out; do
  if [ -d "$dir" ]; then set -- "$@" -L "dependency=$dir"; fi
done
source=$1
output=$2
shift 2
rustc --edition=2021 "$source" --extern rbel_host=tmp/librbel_host.rlib \
  --extern cwp_db="$lib/libcwp_db.rlib" "$@" -o "$output"
