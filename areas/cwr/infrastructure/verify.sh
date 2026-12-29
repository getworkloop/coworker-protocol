#!/usr/bin/env bash
# Disposable x86_64 Linux GitHub runner. Add the test address to loopback only.
set -euo pipefail
test "$(uname -sm)" = "Linux x86_64"
infra=areas/cwr/infrastructure
work=$(mktemp -d)
echo "::group::Native build and endpoint tests"
nix-build "$infra" -A package -o "$work/native"
if [[ -f "$infra/package.rbel.md" ]] || grep -q '^# Generated from package[.]rbel[.]md' "$infra/default.nix"; then
  "$work/native/share/teamworkloop/projects/rbel-log/target/debug/rbel-log" \
    :memory: "$infra/package.rbel.md" > "$work/default.nix"
  diff -u "$infra/default.nix" "$work/default.nix"
fi
nix-build "$infra" -A deno -o "$work/deno"
"$work/deno/bin/deno" test --no-config --no-lock --cached-only "$infra/start_test.ts"
echo "::endgroup::"
native=$work/native/bin/teamworkloop
python3 "$infra/smoke.py" "$native"

echo "::group::OCI archive"
nix-build "$infra" -A image -o "$work/graph.tar"
tar -xOf "$work/graph.tar" index.json | python3 -c 'import json,sys; assert json.load(sys.stdin)["manifests"]'
image=$(podman pull -q "oci-archive:$work/graph.tar")
echo "::endgroup::"
python3 "$infra/smoke.py" "podman:$image"

address=192.168.254.199
sudo ip address add "$address/32" dev lo
trap 'sudo ip address del "$address/32" dev lo' EXIT
python3 "$infra/smoke.py" "$native" "$address"
python3 "$infra/smoke.py" "podman:$image" "$address"
python3 "$infra/management.py" "$native" "$address"
python3 "$infra/management.py" "podman:$image" "$address"
