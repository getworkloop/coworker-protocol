#!/bin/sh
set -eu

# A missing base (e.g. a multi-commit push beyond the shallow checkout)
# should cost a build, never skip one.
if git rev-parse --verify --quiet "$1^{commit}" >/dev/null &&
   git diff --quiet "$1" -- coworkers/bin/rbel coworkers/rbel-bootstrap areas/rbel \
       projects/cwp-launch/examples/document-edit/trace.rbel.md flake.nix flake.lock \
       config/check-default-build.sh config/ci.rbel.md .github/workflows/rbel-tests.yml
then
    echo "No default build inputs changed."
    exit 0
fi

if [ "${GITHUB_ACTIONS:-}" = true ]; then
    rustup component add llvm-tools-preview
fi
unset RBEL_BUILD_MODE RBEL_IMAGE_CACHE
XDG_CACHE_HOME=$(mktemp -d)
export XDG_CACHE_HOME
trap 'rm -rf -- "$XDG_CACHE_HOME"' EXIT
result=$(./coworkers/bin/rbel --eval t)
if [ "$result" != t ]; then
    echo "Expected t from the default RBel build, got '$result'." >&2
    exit 1
fi
