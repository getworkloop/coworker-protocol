#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
target=${CARGO_TARGET_DIR:-target/concurrency}
cargo build --locked --release --features test-gate --target-dir "$target"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cp "$target/release/rbel-http" http-server.rbel.md "$tmp/"
for mode in open lock atomic two failure locked-wait flood; do
  python3 tests/overlap.py "$tmp" "$mode"
done
python3 tests/waits.py "$tmp" 2>"$tmp/events" || { cat "$tmp/events"; exit 1; }
grep '^cancel 4' "$tmp/events"
grep '^late 4' "$tmp/events"
python3 tests/capacity.py "$tmp"
