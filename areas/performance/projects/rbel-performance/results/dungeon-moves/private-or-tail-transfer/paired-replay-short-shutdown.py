import json
import statistics
import subprocess
import sys
from pathlib import Path

scratch = Path(__file__).resolve().parent
reference_path = Path("areas/performance/projects/rbel-performance/results/dungeon-moves/merged-main-4a4f8b3/warm-runs/run-0.json")
reference = json.loads(reference_path.read_text())

def transcript(record):
    return [(p["phase"], p["submission"], p["output"]) for p in record["phases"]]

output = scratch / sys.argv[1]
output.mkdir()
binaries = [("baseline", scratch / sys.argv[3]), ("candidate", scratch / sys.argv[2])]
samples = {}
for run in range(6):
    for name, binary in binaries[::1 if run % 2 == 0 else -1]:
        result_path = output / f"{name}-{run}.json"
        with result_path.with_suffix(".log").open("w") as log:
            subprocess.run([sys.executable, str(scratch / "replay-prebuilt-short-shutdown.py"), str(result_path), str(binary)],
                           stdout=log, stderr=subprocess.STDOUT, check=True)
        result = json.loads(result_path.read_text())
        if not result["completed"] or result["provider_calls"] or transcript(result) != transcript(reference):
            raise RuntimeError(f"parity failure: {result_path}")
        if run:
            for phase in result["phases"]:
                samples.setdefault(phase["phase"], {}).setdefault(name, []).append(round(phase["elapsed_seconds"] * 1000))
    print(f"pair {run} matched the archived reference", flush=True)

summary = {
    phase: {
        name: dict(samples_ms=values, median_ms=statistics.median(values), min_ms=min(values), max_ms=max(values))
        for name, values in by_revision.items()
    }
    for phase, by_revision in samples.items()
}
(output / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
print(json.dumps(summary, indent=2), flush=True)
