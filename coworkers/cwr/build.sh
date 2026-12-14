#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
mkdir -p tmp
export RBEL_IMAGE_CACHE="${RBEL_IMAGE_CACHE:-$PWD/tmp/images}"
sh coworkers/rbel-bootstrap/build.sh tmp/cwr-rbel --no-pgo
sh areas/cwp-db/build.sh
sh areas/cwp-db/link.sh coworkers/cwr/main.rs tmp/cwr
