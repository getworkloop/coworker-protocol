#!/bin/sh
set -eu

if [ "${GITHUB_ACTIONS:-}" = true ]; then
    rustup component add llvm-tools-preview
fi
unset RBEL_BUILD_MODE RBEL_IMAGE_CACHE
XDG_CACHE_HOME=$(mktemp -d)
export XDG_CACHE_HOME
trap 'rm -rf -- "$XDG_CACHE_HOME"' EXIT
result=$(./coworkers/bin/rbel --eval t)
if [ "$result" != t ]; then
    echo "Expected t from the default RBel build, got '$result'." >&2
    exit 1
fi

# The isolated launcher cache contains exactly the CLI we just exercised.
set -- "$XDG_CACHE_HOME"/coworker-protocol/rbel/*
test "$#" -eq 1 && test -x "$1" || exit 1
mkdir -p tmp
cp "$1" tmp/rbel-combined
