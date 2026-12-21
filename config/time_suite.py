#!/usr/bin/env python3
"""Run the full RBel suite three times, then partition by median elapsed time."""
import json
import os
from pathlib import Path
import re
from statistics import median
import subprocess
import sys
import time

ROOT = Path("tmp/timing")
CLI = ROOT / "rbel"
HARNESS = ROOT / "rbel-tests"
FULL = ["full-1", "full-2", "full-3"]
SPLIT = ["split-1", "split-2"]


def native(args):
    # Keep the CLI's registration, batch execution and result checks intact.
    if "--list" in args:
        os.execv(HARNESS, [str(HARNESS), *args])
    # Enable libtest timing only in the compiled test process, never during build.
    proc = subprocess.run([HARNESS, *args, "-Z", "unstable-options", "--report-time"],
                          env=dict(os.environ, RUSTC_BOOTSTRAP="1"), stdout=subprocess.PIPE)
    times = {}

    def capture(match):
        name, status, seconds = match.groups()
        if name in times:
            raise ValueError(f"duplicate native test {name}")
        times[name] = float(seconds)
        return f"test {name} ... {status}"

    text = re.sub(r"test ([\w:]+) \.\.\. (ok|FAILED) <([\d.]+)s>(?=\r?$)", capture,
                  proc.stdout.decode(errors="replace"), flags=re.M)
    (ROOT / "native.json").write_text(json.dumps(times))
    sys.stdout.write(text)
    return proc.returncode


def coverage(expected, actual):
    if not expected or sorted(expected) != sorted(actual):
        raise ValueError("incomplete, duplicate or unexpected test results")


def partition(samples):
    for sample in samples:
        coverage(samples[0], sample)
    weights = {ref: median(s[ref] for s in samples) for ref in samples[0]}
    groups = [[], []]
    loads = [0., 0.]
    for ref in sorted(weights, key=lambda r: (-weights[r], r)):
        i = min(range(2), key=lambda n: (loads[n], len(groups[n])))
        groups[i].append(ref)
        loads[i] += weights[ref]
    return groups


def read(label):
    return json.loads((ROOT / (label + ".json")).read_text())


def run(label):
    env = dict(os.environ, RBEL_NATIVE_TESTS=str(Path(__file__).resolve()))
    catalog = json.loads(subprocess.check_output([CLI, "test", "--catalog"], env=env))
    names = {c["ref"]: c for c in catalog}
    coverage(names, [c["ref"] for c in catalog])
    selectors = []
    if label in SPLIT:
        samples = [read(key)["times"] for key in FULL]
        coverage(names, samples[0])
        selectors = partition(samples)[SPLIT.index(label)]
        if not selectors:
            raise ValueError("empty shard")
    (ROOT / "native.json").unlink(missing_ok=True)
    start = time.monotonic()
    proc = subprocess.run([CLI, "test", *selectors], env=env, stdout=subprocess.PIPE, text=True)
    elapsed = time.monotonic() - start
    print(proc.stdout, flush=True)
    proc.check_returncode()
    rows = re.findall(r"^test (.+?) \.\.\. ok \((batch|[\d.]+ ms)\)$", proc.stdout, re.M)
    coverage(selectors or names, [ref for ref, _ in rows])
    native_times = read("native") if (ROOT / "native.json").exists() else {}
    timings = {}
    for ref, value in rows:
        if value == "batch":
            target = re.search(r'rust/test "([\w:]+)"', names[ref]["example"])[1]
            timings[ref] = native_times.pop(target)
        else:
            timings[ref] = float(value.split()[0]) / 1000
    if native_times:
        raise ValueError("unexpected native timings")
    result = dict(seconds=elapsed, finished=time.time(), times=timings)
    (ROOT / (label + ".json")).write_text(json.dumps(result))


def report():
    full = [read(key) for key in FULL]
    split = [read(key) for key in SPLIT]
    expected = subprocess.check_output([CLI, "test", "--list"], text=True).splitlines()
    for sample in full:
        coverage(expected, sample["times"])
    coverage(expected, [ref for sample in split for ref in sample["times"]])
    build = read("build")
    build_time = build["finished"] - build["started"]
    ready = max(s["finished"] for s in full)
    baseline = [s["finished"] - build["finished"] for s in full]
    parallel = max(s["finished"] for s in split) - ready
    print(f"## {len(expected)} tests passed exactly once per full run and across both shards")
    print(f"\nShared build took {build_time:.1f}s. Times below include worker startup and artifact downloads.")
    print("\n| Run | Suite seconds | Build plus wall seconds |\n|---|---:|---:|")
    for i, sample in enumerate(full):
        print(f"| Full {i+1} | {sample['seconds']:.1f} | {build_time + baseline[i]:.1f} |")
    pair = " / ".join(f"{s['seconds']:.1f}" for s in split)
    print(f"| Two workers | {pair} | {build_time + parallel:.1f} |")
    print(f"\nMedian full run minus split wall time: {median(baseline) - parallel:+.1f}s.")
    print("\nThe split clock starts when the last baseline finishes. It includes transferring timings, "
          "excludes waiting for the three baselines and stops at the last test result. "
          "These are estimates. Repeat before deciding.")
    print("\n### Longest median test times")
    weights = {ref: median(s["times"][ref] for s in full) for ref in expected}
    for ref in sorted(weights, key=weights.get, reverse=True)[:10]:
        print(f"- {weights[ref]:.3f}s `{ref}`")


if __name__ == "__main__":
    if sys.argv[1].startswith("--"):
        sys.exit(native(sys.argv[1:]))
    if sys.argv[1] == "report":
        report()
    elif sys.argv[1] in FULL + SPLIT:
        run(sys.argv[1])
    else:
        sys.exit("expected full-1..3, split-1..2 or report")
