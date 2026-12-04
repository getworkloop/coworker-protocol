#!/usr/bin/env python3
"""Summarize five saved raw samples; never executes a benchmark."""
from pathlib import Path
import statistics

root = Path(__file__).resolve().parent
samples = {}
for number in range(1, 6):
    for line in (root / f"sample-{number}.txt").read_text().splitlines():
        name, seconds = line.split()
        samples.setdefault(name, []).append(float(seconds) * 1000)
print("case\tmedian_ms\tmin_ms\tmax_ms\tsamples")
for name, values in samples.items():
    if len(values) != 5:
        raise ValueError(f"{name}: expected five samples")
    print(f"{name}\t{statistics.median(values):.6f}\t{min(values):.6f}\t{max(values):.6f}\t5")
