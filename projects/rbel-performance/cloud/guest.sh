#!/bin/bash
set -euo pipefail
# BASE and CANDIDATE are full commit IDs injected by run.sh.
report() {
  curl -fsS --retry 3 -H 'Metadata-Flavor: Google' -X PUT --data-binary @- \
    http://metadata.google.internal/computeMetadata/v1/instance/guest-attributes/cwp/result
}
phase=setup
trap 'echo "failed-$phase" | report' ERR
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq
apt-get install -y -qq curl git nix-bin python3
export NIX_CONFIG="experimental-features = nix-command flakes"
export HOME=/root
cd "$(mktemp -d)"
phase=checkout
git init -q base
cd base
git fetch -q --depth=1 https://github.com/getworkloop/coworker-protocol.git "$BASE" "$CANDIDATE"
git checkout -q --detach "$BASE"
git worktree add -q --detach ../candidate "$CANDIDATE"
cmp flake.lock ../candidate/flake.lock
cmp flake.nix ../candidate/flake.nix
phase=build
nix develop --no-write-lock-file .#pgo -c bash -eu <<'BUILD'
rustc -vV > ../compiler
coworkers/rbel-bootstrap/build.sh ../before --pgo
(cd ../candidate && coworkers/rbel-bootstrap/build.sh ../after --pgo)
BUILD
phase=measure
taskset -c 2 python3 -B <<'PY' > ../result
import json, pathlib, platform, subprocess, sys
sys.path.insert(0, "projects/rbel-performance")
from pipeline.common import digest
from pipeline.pairs import run_pairs, workloads
P = pathlib.Path
doc = P("areas/rbel/benchmark-graph.rbel.md")
out = P("../pairs")
def git(root):
    return subprocess.check_output(["git", "-C", root, "rev-parse", "HEAD"], text=True).strip()
record = dict(base=git("."), candidate=git("../candidate"), kernel=platform.release(),
              cpu=next(line for line in P("/proc/cpuinfo").read_text().splitlines()
                       if line.startswith("model name")), compiler=P("../compiler").read_text(),
              lock=digest(P("flake.lock")), load_before=P("/proc/loadavg").read_text())
run_pairs(P("../before"), P("../after"), doc, sorted(workloads(doc)), out, group_size=1)
record["load_after"] = P("/proc/loadavg").read_text()
record["files"] = {p.name: p.read_text() for p in out.glob("*.json*")}
print(json.dumps(record))
PY
phase=upload
gzip -c ../result | base64 -w0 | report
trap - ERR
