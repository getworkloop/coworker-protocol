#!/bin/sh
# From the unpacked source directory. Invoke only during an exclusive slot.
set -eu
d=experiments/block-tree
mkdir -p results "$d/out"
exec >results/progress.log 2>&1
echo "$$"
date -u
uname -sm
rustc -vV
python3 --version
lscpu
free -b
ulimit -s 65536
export RUST_MIN_STACK=67108864
if [ -n "${RBEL_HOST_LIB:-}" ]; then
    rustc --edition=2021 -O "$d/cwr.rs" --extern host="$RBEL_HOST_LIB" -o "$d/out/cwr"
elif [ -n "${RBEL_BLOCK_HOST:-}" ]; then
    cp "$RBEL_BLOCK_HOST" "$d/out/cwr"
else
    RBEL_SCHEDULING=0 sh coworkers/rbel-bootstrap/build.sh "$d/out/libhost.rlib" --crate-type=rlib --crate-name host
    rustc --edition=2021 -O "$d/cwr.rs" --extern host="$d/out/libhost.rlib" -o "$d/out/cwr"
fi
sha256sum "$d/out/cwr"
trial() {
    base="results/$1-$2"
    date -u
    echo "$@"
    python3 -B experiments/authorized-counts/run.py "$@" >"$base.csv" 2>"$base.log"
    grep -q '^verified:' "$base.csv"
    grep '^subscribe-' "$base.csv"
    date -u
}
trial 3 paired --verify
test "$(grep -c '^verified:' results/3-paired.csv)" -eq 2
trial 10000 paired
test "$(grep -c '^verified:' results/10000-paired.csv)" -eq 2
echo complete
