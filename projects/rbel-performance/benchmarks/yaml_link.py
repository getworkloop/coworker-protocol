"""Time fresh RBel processes and verify the complete YAML outside the timer."""

import argparse
from pathlib import Path
import statistics
import subprocess
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
DOCUMENT = (HERE / "yaml-link.rbel.md").relative_to(ROOT)
PREFIX = b'"jobs":\n  "link":\n    "steps":\n      -\n        "run": |2+\n'


def expected(script):
    return PREFIX + b"".join(
        b"          " + line if line != b"\n" else line
        for line in script.splitlines(keepends=True)
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path, help="path to the RBel executable")
    parser.add_argument("--repeat", type=int, default=1, help="pairs of samples")
    args = parser.parse_args()
    if args.repeat < 1:
        parser.error("--repeat must be positive")
    binary = args.binary.resolve(strict=True)
    source = (HERE / "link-stack.py.txt").read_bytes()
    cases = [("short", ["--short"], b"pass\n"), ("full", [], source)]
    samples = {name: [] for name, _, _ in cases}
    for i in range(args.repeat):
        for name, flags, script in cases:
            command = [binary, DOCUMENT, *flags]
            start = time.perf_counter()
            actual = subprocess.check_output(command, cwd=ROOT)
            elapsed = time.perf_counter() - start
            if actual != expected(script):
                raise SystemExit(f"{name}: generated YAML differs from expected bytes")
            samples[name].append(elapsed)
            print(f"{i + 1} {name}: {len(script)} bytes, {elapsed:.3f} s, verified", flush=True)
    for name, times in samples.items():
        print(f"{name} median: {statistics.median(times):.3f} s")


if __name__ == "__main__":
    main()
