#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
mkdir -p tmp
export RBEL_IMAGE_CACHE="${RBEL_IMAGE_CACHE:-$PWD/tmp/images}"
sh coworkers/rbel-bootstrap/build.sh tmp/librbel_host.rlib --crate-type=rlib --crate-name=rbel_host -A dead_code
cargo build --locked --manifest-path areas/cwp-db/Cargo.toml --target-dir tmp/db-target
sh areas/cwp-db/link.sh areas/cwp-db/host.rs tmp/cwp-db
