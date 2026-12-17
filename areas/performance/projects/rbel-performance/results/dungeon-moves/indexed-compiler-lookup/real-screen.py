"""Run one matched provider-free PTY screen of the unchanged Dungeon moves."""

import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys


ROOT = Path(__file__).resolve().parent
SOURCE = ROOT / "source"
BASELINE = Path("/tmp/rbel-len-source-replay/rbel")
BASELINE_SHA = "cee925b837e678f55a7cc543ee8ba5fde23ae02cd6ff659756b8164ee521e0c3"
REFERENCE = ROOT / "control.json"
REFERENCE_SHA = "e75c984165f7dec838e027d1a43e86ea7b37a91ee1f54347dcc4f84e18108234"
PROXY = ROOT / "repro-dungeon-native.py"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def transcript(result):
    assert result["completed"] and result["provider_calls"] == 0
    return [(p["phase"], p["submission"], p["output"]) for p in result["phases"]]


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--candidate", type=Path, required=True)
parser.add_argument("--output", type=Path, required=True)
args = parser.parse_args()
candidate = args.candidate.resolve(strict=True)
output = args.output.resolve()
output.mkdir(parents=True)
assert digest(BASELINE) == BASELINE_SHA
assert digest(REFERENCE) == REFERENCE_SHA
built = json.loads((ROOT / "runtime-build-metadata.json").read_text())
assert built["exit_code"] == 0 and digest(candidate) == built["binary_sha256"]
frozen = json.loads((ROOT / "frozen-source.json").read_text())
for name, sha in frozen["production_files"].items():
    assert digest(SOURCE / "coworkers/rbel-bootstrap" / name) == sha
assert digest(candidate) != BASELINE_SHA
binaries = {"baseline": BASELINE, "candidate": candidate}
sources = ["projects/cwp-launch/repro-dungeon-repl.py",
           "projects/cwp-launch/results/dungeon-dogfood-2026-12-03.rbel.md",
           "areas/cwp/text-adventuring/invocation-dungeon-crawler.rbel.md",
           "areas/cwr/runtime.rbel.md"]
metadata = {"base": "2eaf829", "reference": str(REFERENCE), "reference_sha256": digest(REFERENCE),
            "driver_sha256": digest(PROXY), "workload": {p: digest(SOURCE / p) for p in sources},
            "native_builds": {key: {"path": str(path), "sha256": digest(path)}
                              for key, path in binaries.items()}}
(output / "metadata.json").write_text(json.dumps(metadata, indent=2) + "\n")
reference = transcript(json.loads(REFERENCE.read_text()))
results = {}
for name, binary in binaries.items():
    raw = output / f"{name}.json"
    with (output / f"{name}.log").open("wb") as log:
        subprocess.run([sys.executable, str(PROXY), str(raw), str(binary)], cwd=SOURCE,
                       stdout=log, stderr=subprocess.STDOUT, check=True, timeout=660)
    result = json.loads(raw.read_text())
    assert transcript(result) == reference, name
    results[name] = {p["phase"]: round(p["elapsed_seconds"] * 1000) for p in result["phases"]}
    print(f"{name}: exact original transcript, zero providers", flush=True)
summary = {"pairs": 1, "screen_only": True, "exact_rendered_output": True, "milliseconds": results}
(output / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
print(json.dumps(summary, indent=2))
