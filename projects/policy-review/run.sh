#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
bin=${RBEL_LOG:-projects/rbel-log/target/debug/rbel-log}
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
for phase in record reopen; do
  "$bin" "$dir/graph.sqlite" projects/policy-review/test.rbel.md
  printf '\n'
done
