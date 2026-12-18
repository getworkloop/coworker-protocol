"""Run the checked Echo documents five times and print milliseconds per operation."""
import csv
from decimal import Decimal
from pathlib import Path
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[5]


def measure():
    documents = sorted(HERE.glob("benchmark-echo*.rbel.md")) + [HERE / "bootstrap-test.rbel.md"]
    samples = {}
    for doc in documents:
        for name in re.findall(r"^```rbel id=(\S+) example", doc.read_text(), re.M):
            if name in samples:
                raise ValueError(f"Duplicate ID {name}")
            samples[name] = []
    for run in range(5):
        for doc in documents:
            output = subprocess.check_output(
                ["./coworkers/bin/rbel", "--benchmark", str(doc.relative_to(ROOT))],
                cwd=ROOT, text=True)
            for line in output.splitlines():
                name, seconds = line.split()
                samples[name].append(Decimal(seconds) * 1000)
        if not samples or any(len(row) != run + 1 for row in samples.values()):
            raise ValueError("Missing or duplicate measurements")
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["workload", "median_ms", "min_ms", "max_ms", "run1", "run2", "run3", "run4", "run5"])
    for name, row in samples.items():
        writer.writerow([name, sorted(row)[2], min(row), max(row), *row])


if __name__ == "__main__":
    measure()
