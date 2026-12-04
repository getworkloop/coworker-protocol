"""Independently audit the frozen planner-decline confirmation artifacts."""

import hashlib
import json
from pathlib import Path
import re
import statistics
import subprocess


ROOT = Path(__file__).resolve().parent
BASE = "2eaf829"
RUNTIME = "695e192"
SCREEN_HEAD = "a0df9dc"
VARIANTS = ("baseline", "candidate")
PHASES = ("startup", "load_prepared_adventure", "examine_bell", "leave_crypt")
DOCUMENTS = ("benchmark", "benchmark-graph", "benchmark-slow")


def digest(data):
    return hashlib.sha256(data).hexdigest()


def git_file(revision, name):
    return subprocess.check_output(["git", "show", f"{revision}:{name}"])


def stats(values):
    return {"samples_ms": values, "median_ms": statistics.median(values),
            "min_ms": min(values), "max_ms": max(values)}


metadata = json.loads((ROOT / "frozen-source.json").read_text())
binaries = json.loads((ROOT / "runtime-hashes.json").read_text())
for file, expected in metadata["files"].items():
    for revision in (RUNTIME, SCREEN_HEAD):
        assert digest(git_file(revision, file)) == expected, (revision, file)
    assert digest((ROOT / "source" / file).read_bytes()) == expected, file
for file in ("areas/rbel/bel.rbel.md", "areas/rbel/rbel.rbel.md"):
    assert git_file(BASE, file) == git_file(RUNTIME, file) == (ROOT / "source" / file).read_bytes(), file
for name, slug in (("rbel", "candidate"), ("native-tests", "tests")):
    assert digest((ROOT / name).read_bytes()) == binaries[f"{slug}_sha256"]
assert digest(Path("/tmp/rbel-len-source-replay/rbel").read_bytes()) == (
    "cee925b837e678f55a7cc543ee8ba5fde23ae02cd6ff659756b8164ee521e0c3"
)
for name in (
    *(f"areas/rbel/{document}.rbel.md" for document in DOCUMENTS),
    "projects/cwp-launch/repro-dungeon-repl.py",
    "projects/cwp-launch/results/dungeon-dogfood-2026-12-03.rbel.md",
    "areas/cwp/text-adventuring/invocation-dungeon-crawler.rbel.md",
    "areas/cwr/runtime.rbel.md",
):
    assert git_file(BASE, name) == (ROOT / "source" / name).read_bytes(), name


real = {name: {phase: [] for phase in PHASES} for name in VARIANTS}
control = json.loads(Path("/tmp/rbel-profile-after-len/control.json").read_text())
reference = [(p["phase"], p["submission"], p["output"]) for p in control["phases"]]
for pair in range(6):
    for name in VARIANTS:
        result = json.loads((ROOT / "real-confirmation" / f"{name}-{pair}.json").read_text())
        assert result["completed"] and result["provider_calls"] == 0, (name, pair)
        observations = result["phases"]
        values = [(item["phase"], item["submission"], item["output"]) for item in observations]
        assert tuple(item[0] for item in values) == PHASES
        assert values == reference, (name, pair)
        if pair:
            for phase, item in zip(PHASES, observations, strict=True):
                real[name][phase].append(round(item["elapsed_seconds"] * 1000))


documents = {name: {} for name in VARIANTS}
targets_ms = {}
official = None
for pair in range(5):
    for name in VARIANTS:
        row = {}
        for doc in DOCUMENTS:
            path = ROOT / "document-confirmation" / f"{name}-{pair}-{doc}.stdout.txt"
            for line in path.read_text().splitlines():
                key, seconds = line.split()
                assert key not in row, (name, pair, key)
                millisecond = float(seconds) * 1000
                assert millisecond >= 0, (name, pair, key)
                row[key] = millisecond
                target_ms = 20 if doc == "benchmark-slow" else 1
                assert targets_ms.setdefault(key, target_ms) == target_ms
        assert len(row) == 64, (name, pair, len(row))
        if official is None:
            official = set(row)
        assert set(row) == official, (name, pair, set(row) ^ official)
        for key, millisecond in row.items():
            documents[name].setdefault(key, []).append(millisecond)


stages = json.loads((ROOT / "test-stages.json").read_text())
assert len(stages) == 10 and stages[0]["name"] == "native-full"
for stage in stages:
    report = (ROOT / f'{stage["name"]}.txt').read_text()
    observed = re.search(r"test result: ok\. (\d+) passed; 0 failed", report)
    assert observed and int(observed[1]) > 0, stage["name"]
    stage["passed"] = int(observed[1])
assert stages[0]["passed"] == 192


def compare(data):
    summary = {}
    for key in sorted(data["baseline"]):
        baseline = stats(data["baseline"][key])
        candidate = stats(data["candidate"][key])
        summary[key] = {"baseline": baseline, "candidate": candidate,
                        "change_percent": 100 * (candidate["median_ms"] / baseline["median_ms"] - 1),
                        "ranges_overlap": max(baseline["min_ms"], candidate["min_ms"])
                        <= min(baseline["max_ms"], candidate["max_ms"])}
    return summary


real_summary = compare(real)
doc_summary = compare(documents)
new_target_misses = [
    key for key, data in doc_summary.items()
    if data["baseline"]["median_ms"] <= targets_ms[key] < data["candidate"]["median_ms"]
]
output = {"frozen_runtime": RUNTIME, "tests": stages,
          "real_exact_output_pairs_including_prime": 6,
          "provider_calls": 0, "official_expectations_passed": 640,
          "real": real_summary, "documents": doc_summary,
          "flagged_real": [k for k, v in real_summary.items() if v["change_percent"] > 10],
          "flagged_documents": [k for k, v in doc_summary.items() if v["change_percent"] > 10],
          "new_document_target_misses": new_target_misses}
(ROOT / "independent-audit.json").write_text(json.dumps(output, indent=2) + "\n")
print(json.dumps({"real": real_summary, "flagged_real": output["flagged_real"],
                  "flagged_documents": output["flagged_documents"],
                  "new_document_target_misses": new_target_misses}, indent=2))
