#!/usr/bin/env python3
"""Take serial document benchmark samples using a prebuilt RBel executable."""

import argparse
import hashlib
import json
from pathlib import Path
import statistics
import subprocess
import time


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--samples", type=int, default=5)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if args.samples < 1:
        parser.error("--samples must be positive")
    root = Path(__file__).resolve().parents[4]
    binary = args.binary.resolve(strict=True)
    document = root / "areas/rbel/benchmark-text.rbel.md"
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    metadata = {
        "revision": subprocess.check_output(
            ["git", "rev-parse", "HEAD"], cwd=root, text=True
        ).strip(),
        "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
        "document_sha256": hashlib.sha256(document.read_bytes()).hexdigest(),
        "sample_count": args.samples,
        "timing": "native --benchmark seconds/op; setup and exact-result check excluded",
    }
    (output / "metadata.json").write_text(json.dumps(metadata, indent=2) + "\n")
    measurements = {}
    expected_ids = None
    for sample in range(1, args.samples + 1):
        started = time.monotonic()
        result = subprocess.run(
            [str(binary), "--benchmark", str(document)],
            cwd=root, text=True, capture_output=True, timeout=600,
        )
        (output / f"sample-{sample}.stdout.txt").write_text(result.stdout)
        (output / f"sample-{sample}.stderr.txt").write_text(result.stderr)
        result.check_returncode()
        rows = [line.split() for line in result.stdout.splitlines()]
        if any(len(row) != 2 for row in rows):
            raise RuntimeError("unexpected benchmark output")
        ids = [row[0] for row in rows]
        if len(set(ids)) != len(ids) or (expected_ids is not None and ids != expected_ids):
            raise RuntimeError("duplicate or inconsistent benchmark IDs")
        expected_ids = ids
        for identifier, seconds in rows:
            measurements.setdefault(identifier, []).append(float(seconds))
        print(f"Sample {sample}/{args.samples}: exact outputs verified; "
              f"{time.monotonic() - started:.2f} s wall", flush=True)
    summary = {
        identifier: {
            "seconds": values,
            "median_ms": statistics.median(values) * 1000,
            "min_ms": min(values) * 1000,
            "max_ms": max(values) * 1000,
        }
        for identifier, values in measurements.items()
    }
    (output / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    for identifier, row in summary.items():
        print(f"{identifier}: {row['median_ms']:.3f} ms "
              f"({row['min_ms']:.3f}–{row['max_ms']:.3f})", flush=True)


if __name__ == "__main__":
    main()
