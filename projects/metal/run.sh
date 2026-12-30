#!/bin/bash
set -eu
cd "$(dirname "$0")/../.."
export XDG_CACHE_HOME="$PWD/tmp" RBEL_BUILD_MODE=planner
if ! command -v rustc >/dev/null; then
  export PATH="/nix/store/7140hfasdvg5w7r26004bcdjpjbsybnw-rust-minimal-1.100.0/bin:$PATH"
fi
case ${1:-metal} in
  metal) exec node projects/metal/web/server.mjs projects/metal/pack.rbel.md 3 ;;
  tasks) export PORT=${PORT:-19268}; exec node projects/metal/web/server.mjs projects/metal/web/demo.rbel.md 5 ;;
  *) exit 2 ;;
esac
