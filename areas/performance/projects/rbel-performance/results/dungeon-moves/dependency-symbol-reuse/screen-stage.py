"""Run fresh diagnostic processes for alternating dependency-walk samples."""
import argparse
import json
import os
from pathlib import Path
import re
from statistics import median
import subprocess

parser = argparse.ArgumentParser()
parser.add_argument("baseline", type=Path)
parser.add_argument("candidate", type=Path)
parser.add_argument("fixture", type=Path)
parser.add_argument("output", type=Path)
parser.add_argument("--pairs", type=int, default=3)
options = parser.parse_args()
options.output.mkdir()
decline = re.compile(
    r'^RBEL_REGION_BUDGET_DECLINE names=\["cwr/demo-request-message-invocation"\] '
    r'globe_ns=(\d+) walk_ns=(\d+)$', re.MULTILINE)
reuse = re.compile(r"^RBEL_REGION_WARM_REUSE bench-warm-request-control$", re.MULTILINE)
rows = {"baseline": [], "candidate": []}
for number in range(options.pairs):
    binaries = [("baseline", options.baseline), ("candidate", options.candidate)]
    for key, binary in binaries if number % 2 == 0 else reversed(binaries):
        result = subprocess.run(
            [binary.resolve(), "--benchmark", options.fixture.resolve()],
            env={**os.environ, "RBEL_REPORT_BENCH_REGIONS": "1"},
            capture_output=True, text=True, check=True,
        )
        stem = options.output / f"{number+1}-{key}"
        stem.with_suffix(".stdout.txt").write_text(result.stdout)
        stem.with_suffix(".stderr.txt").write_text(result.stderr)
        (collection, walk), = decline.findall(result.stderr)
        assert len(reuse.findall(result.stderr)) == 20
        rows[key].append({"globe_ns": int(collection), "walk_ns": int(walk)})
report = {}
for stage in ("globe_ns", "walk_ns"):
    report[stage] = {}
    for key, samples in rows.items():
        raw = [sample[stage] for sample in samples]
        report[stage][key] = {
            "samples": raw, "median": median(raw), "min": min(raw), "max": max(raw),
        }
(options.output / "summary.json").write_text(json.dumps(report, indent=2) + "\n")
print(json.dumps(report, indent=2))
