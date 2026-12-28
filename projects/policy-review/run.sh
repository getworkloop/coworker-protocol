#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
bin=${RBEL_LOG:-projects/rbel-log/target/debug/rbel-log}
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
for phase in record reopen; do
  "$bin" "$dir/graph.sqlite" projects/policy-review/test.rbel.md >"$dir/$phase"
  cat "$dir/$phase"
  printf '\n'
  case "$phase" in
    record) grep -Fxq '(passed publications 10 15)' "$dir/$phase" ;;
    reopen) grep -q '^passed restart,' "$dir/$phase" ;;
  esac
done
