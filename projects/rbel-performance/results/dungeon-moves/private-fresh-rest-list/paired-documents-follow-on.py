import json
import re
import statistics
import subprocess
import sys
from pathlib import Path

scratch = Path(__file__).resolve().parent
candidate = sys.argv[1]
out = scratch / (candidate + "-documents")
out.mkdir()
runner = Path("areas/rbel/benchmark.rbel.md").read_text()
table = runner.split("buckets = {", 1)[1].split("\n}", 1)[0]
document_tiers = {}
for line in table.splitlines():
    if re.match(r'^    "[^"]+": Bucket', line):
        tier = line.split('"')[1]
    for name in re.findall(r'"(benchmark-[^"]+\.rbel\.md)"', line):
        document_tiers[Path("areas/rbel") / name] = tier
fence = re.compile(r'^```rbel[ \t]+[^\n]*?(?<!\S)example(?=[ \t]|$)', re.MULTILINE)
measurements = {}
for run in range(5):
    for runtime in (("baseline", candidate) if run % 2 == 0 else (candidate, "baseline")):
        seen = set()
        for document, tier in document_tiers.items():
            if not fence.search(document.read_text()):
                continue
            binary = sys.argv[2] if runtime == "baseline" else runtime
            result = subprocess.check_output([scratch / binary, "--benchmark", document], text=True)
            (out / f"{run+1}-{runtime}-{document.stem}.txt").write_text(result)
            for line in result.splitlines():
                identifier, seconds = line.split()
                assert identifier not in seen, identifier
                seen.add(identifier)
                measurements.setdefault(identifier, {"tier": tier}).setdefault(runtime, []).append(float(seconds))
        print(f"sample {run+1} {runtime}: {len(seen)} expectations passed", flush=True)
limits = {"0-nano": .001, "0-micro": .001, "1ms": .001, "10ms": .01, "20ms": .02,
          "100ms": .1, "1s": 1, "10s": 10, "1min": 60}
flags = {}
for identifier, row in measurements.items():
    before, after = row["baseline"], row[candidate]
    assert len(before) == len(after) == 5, identifier
    low, high = statistics.median(before), statistics.median(after)
    limit = limits.get(row["tier"], float("inf"))
    strict = row["tier"].startswith("0-")
    meets = lambda v: v < limit if strict else v <= limit
    row["regression_percent"] = 100 * (high - low) / low if low else None
    row["new_target_miss"] = meets(low) and not meets(high)
    row["overlapping_ranges"] = max(min(before), min(after)) <= min(max(before), max(after))
    if row["new_target_miss"] or (row["regression_percent"] or 0) > 10:
        flags[identifier] = row
(out / "summary.json").write_text(json.dumps(measurements, indent=2) + "\n")
print(json.dumps(flags, indent=2), flush=True)
