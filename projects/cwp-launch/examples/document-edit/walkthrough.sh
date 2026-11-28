#!/bin/sh
set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
exec "$here/../../../../coworkers/bin/rbel" --apply-fixtures "$here/trace.rbel.md" "$@"
