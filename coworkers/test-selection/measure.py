"""Local only. Compare a trusted full test binary with the proposed subset."""
import argparse
import json
from pathlib import Path
import subprocess
import time

from shadow import read_suite, read_examples


def timed(binary, names, expected):
    start = time.monotonic()
    if all(name.startswith("~@/") for name in expected):
        output = subprocess.check_output([binary, "test", *names], text=True)
        results, _ = read_examples(output, [{"ref": ref} for ref in expected])
    else:
        output = subprocess.check_output([binary, *(["--exact"] if names else []), *names], text=True)
        results, _ = read_suite(output, subset=bool(names))
    elapsed = time.monotonic() - start
    if set(results) != set(expected):
        raise ValueError("Test catalog changed or filters did not match")
    return elapsed


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("report", type=Path)
    parser.add_argument("binary", type=Path)
    args = parser.parse_args()
    plan = json.loads(args.report.read_text())
    if plan["fallback"] or plan["missed"] or not plan["selected"]:
        parser.error("Need a complete prediction without missed failures")
    full = timed(args.binary.resolve(), [], plan["choices"])
    subset = timed(args.binary.resolve(), plan["selected"], plan["selected"])
    print(f"Full {full:.2f}s, subset {subset:.2f}s, execution savings {full - subset:.2f}s")
    print(f"Decision latency measured separately: {plan['seconds']}s")
