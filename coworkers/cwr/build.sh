#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
mkdir -p tmp
export RBEL_IMAGE_CACHE="${RBEL_IMAGE_CACHE:-$PWD/tmp/images}"
case "${1:-}" in
    "") sh coworkers/rbel-bootstrap/build.sh tmp/cwr-rbel --no-pgo ;;
    --host-only) test -x tmp/cwr-rbel ;;
    *) echo 'usage: build.sh [--host-only]' >&2; exit 2 ;;
esac
sh coworkers/rbel-bootstrap/build.sh tmp/librbel_host.rlib --crate-type=rlib --crate-name=rbel_host -A dead_code
rustc --edition=2021 coworkers/cwr/main.rs --extern rbel_host=tmp/librbel_host.rlib -o tmp/cwr
