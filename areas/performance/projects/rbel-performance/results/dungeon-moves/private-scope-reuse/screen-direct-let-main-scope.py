import json
from pathlib import Path
import statistics
import subprocess

root = Path(__file__).resolve().parent
output = root / "direct-let-main-scope-screen"
output.mkdir()
source = Path("areas/rbel/benchmark-0-nano.rbel.md")
names = ("direct-let-main", "direct-let-main-scope")
results = {}
for sample in range(3):
    for name in names if sample % 2 == 0 else reversed(names):
        raw = subprocess.check_output([root/name, "--benchmark", source], text=True)
        (output / f"{sample+1}-{name}.txt").write_text(raw)
        for line in raw.splitlines():
            case, elapsed = line.split()
            results.setdefault(case, {}).setdefault(name, []).append(round(float(elapsed)*1e9))
summary = {
    case: {
        name: {"samples_ns": samples, "median_ns": statistics.median(samples),
               "min_ns": min(samples), "max_ns": max(samples)}
        for name, samples in rows.items()
    }
    for case, rows in results.items()
}
(output / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
print(json.dumps(summary, indent=2))
