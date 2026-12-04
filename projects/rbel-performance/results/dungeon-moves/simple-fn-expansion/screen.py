"""Screen the optional host fn plan with the unchanged thirteen-case fixture."""

import argparse
import csv
import hashlib
import json
from pathlib import Path
import statistics
import subprocess


BASELINE_SHA = "cee925b837e678f55a7cc543ee8ba5fde23ae02cd6ff659756b8164ee521e0c3"
FIXTURE_SHA = "8672026cfd43d6fc6083aa7cc9c681281a8ffe7334fb735c923035bd57782f75"
FIXTURE = Path("/tmp/rbel-host-fn-probes/transformers.rbel.md")
BASELINE = Path("/tmp/rbel-len-source-replay/rbel")
PRIMARY = "host-expand-pattern-fn-one-direct"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--candidate", required=True, type=Path)
parser.add_argument("--output", required=True, type=Path)
args = parser.parse_args()
candidate = args.candidate.resolve(strict=True)
assert digest(BASELINE) == BASELINE_SHA and digest(FIXTURE) == FIXTURE_SHA
assert digest(candidate) != BASELINE_SHA
args.output.mkdir(parents=True)
binaries = {"baseline": BASELINE, "candidate": candidate}
metadata = {
    "base": "2eaf829", "fixture": str(FIXTURE), "fixture_sha256": FIXTURE_SHA,
    "binaries": {name: {"path": str(path), "sha256": digest(path)}
                 for name, path in binaries.items()},
    "pairs": 5, "primary": PRIMARY, "retention_minimum_reduction_percent": 10,
}
(args.output / "metadata.json").write_text(json.dumps(metadata, indent=2) + "\n")
observations = {name: {} for name in binaries}
cases = None
for pair in range(5):
    order = ("baseline", "candidate") if pair % 2 == 0 else ("candidate", "baseline")
    for variant in order:
        command = [str(binaries[variant]), "--benchmark", str(FIXTURE)]
        outcome = subprocess.run(command, capture_output=True, timeout=120)
        stem = args.output / f"pair-{pair + 1}-{variant}"
        stem.with_suffix(".stdout.txt").write_bytes(outcome.stdout)
        stem.with_suffix(".stderr.txt").write_bytes(outcome.stderr)
        stem.with_suffix(".status.json").write_text(json.dumps({
            "command": command, "returncode": outcome.returncode,
        }, indent=2) + "\n")
        outcome.check_returncode()
        measured = [line.split() for line in outcome.stdout.decode().splitlines()]
        observed = [case for case, _ in measured]
        assert len(observed) == 13 and len(set(observed)) == 13 and PRIMARY in observed
        if cases is None:
            cases = observed
        assert cases == observed
        for case, seconds in measured:
            observations[variant].setdefault(case, []).append(float(seconds) * 1_000_000)
    print(f"Pair {pair + 1} passed all 13 expectations in both variants", flush=True)


def stats(values):
    return [statistics.median(values), min(values), max(values)]


with (args.output / "summary.tsv").open("w") as output:
    writer = csv.writer(output, delimiter="\t", lineterminator="\n")
    writer.writerow(["case", "baseline_median_us", "baseline_min_us", "baseline_max_us",
                     "candidate_median_us", "candidate_min_us", "candidate_max_us",
                     "reduction_percent"])
    for case in cases:
        baseline = stats(observations["baseline"][case])
        candidate = stats(observations["candidate"][case])
        reduction = 100 * (1 - candidate[0] / baseline[0])
        writer.writerow([case, *[f"{value:.6f}" for value in (*baseline, *candidate, reduction)]])
(args.output / "samples.json").write_text(json.dumps(observations, indent=2) + "\n")
print((args.output / "summary.tsv").read_text(), end="")
