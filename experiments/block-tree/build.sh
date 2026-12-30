#!/bin/sh
set -eu
cd "$(dirname "$0")"
mkdir -p out
pin=275cb503295a07a332e603de6f10b568638f8e41
git -C ../.. archive "$pin" coworkers/rbel-bootstrap areas projects | tar -xf - -C out
RBEL_SCHEDULING=0 out/coworkers/rbel-bootstrap/build.sh out/libhost.rlib --crate-type=rlib --crate-name host
sh link.sh
