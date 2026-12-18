"""Compare the same two optimized executables at both original path lengths."""
import argparse
import hashlib
import json
import math
from pathlib import Path
import shutil
from statistics import median
import subprocess
import sys

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("baseline", type=Path)
parser.add_argument("candidate", type=Path)
parser.add_argument("work", type=Path, help="parent for new executable directories")
parser.add_argument("out", type=Path, help="directory for new samples")
args = parser.parse_args()
runner = Path("areas/performance/projects/rbel-performance/results/json-regions/pairs.py")
json_doc = Path("areas/rbel/benchmark-json-decode-micro.rbel.md")
micro_doc = Path("areas/rbel/benchmark-0-micro.rbel.md")
floors = {"json-decode-string-1": 3.30, "json-decode-empty-object-schema": 2.54}
arithmetic = "bel-add-fractions"
baseline, trial = args.baseline, args.candidate


def digest(path):
    return hashlib.sha256(path.read_bytes()).digest()


def install(ports, sources):
    for port, source in zip(ports, sources):
        shutil.copy(source, port)
        assert digest(port) == digest(source)


def measure(directory, ports, label, count, document, primary):
    output = directory / (label + ".jsonl")
    subprocess.run([sys.executable, runner, *ports, str(count), document, primary, output],
                   stdout=subprocess.DEVNULL, check=True)
    pairs = [json.loads(line) for line in output.read_text().splitlines()]
    assert len(pairs) == count
    assert all(p["order"] == ("BA" if i % 2 else "AB") for i, p in enumerate(pairs))
    return pairs


def groups(pairs, key, size):
    changes = [100 * (1 - p["B"][key] / p["A"][key]) for p in pairs]
    assert len(changes) % size == 0
    return [median(changes[i:i + size]) for i in range(0, len(changes), size)]


def compare(width):
    out = args.out / str(width)
    out.mkdir()
    ports = [args.work / ("cross-" + suffix).ljust(width, "0") / "native"
             for suffix in ("aa", "ab")]
    for port in ports:
        port.parent.mkdir(mode=0o700)
    install(ports, (baseline, baseline))
    noise = measure(out, ports, "noise", 15, json_doc, next(iter(floors)))
    limits = {}
    for key, minimum in floors.items():
        variation = median(map(abs, groups(noise, key, 3)))
        limits[key] = max(minimum, math.ceil(200 * variation) / 100)
        print(width, key, "variation", variation, "floor", limits[key], flush=True)
    measure(out, ports, "micro-noise", 50, micro_doc, arithmetic)
    passed = True
    for stage, count, wins in (("screen", 15, 4), ("confirm", 30, 8)):
        if stage == "confirm":
            ports.reverse()
        install(ports, (baseline, trial))
        pairs = measure(out, ports, stage, count, json_doc, next(iter(floors)))
        for key, limit in limits.items():
            changes = groups(pairs, key, 3)
            faster = sum(v > 0 for v in changes)
            print(width, stage, key, median(changes), faster, flush=True)
            passed &= median(changes) >= limit and faster >= wins
        if stage == "screen" and not passed:
            break
    all_pairs = []
    for label in ("micro-first", "micro-second"):
        ports.reverse()
        install(ports, (baseline, trial))
        all_pairs.extend(measure(out, ports, label, 50, micro_doc, arithmetic))
    results = {key: median(groups(all_pairs, key, 10)) for key in all_pairs[0]["A"]}
    print(width, "arithmetic", results[arithmetic], results["bel-add-integers"],
          "lowest gains", sorted(results.items(), key=lambda x: x[1])[:4], flush=True)
    return passed and min(results.values()) >= -10


outcomes = [compare(w) for w in (8, 40)]
if not all(outcomes):
    raise SystemExit("At least one primary or guardrail needs review")
