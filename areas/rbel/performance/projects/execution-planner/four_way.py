"""Run the native RBel comparison from any directory. See FOUR-WAY.md."""
import argparse
import json
import os
from pathlib import Path
import platform
import statistics
import subprocess
import tempfile
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
MODES = ("baseline", "pgo", "planner", "combined")
ECHO = "projects/rbel-performance/benchmarks/echo-probe/benchmark-echo"
LAUNCHER = "coworkers/bin/rbel"


def control():
    # Four misses spend the 128-cell budget. Another 36 misses and a
    # first-position hit avoid 1153 cell visits per indexed invocation.
    return f"""# Native planner positive control

```rbel code
(namespace nil)
(set rights '({"(red a (read)) " * 40}(blue a (read))))
(def select-right (who keys op)
  (some (fn ((key owner ops)) (and (id owner who) (mem key keys) (mem op ops))) rights))
```

```rbel id=long-search example calls=100
(select-right 'a '({"blue " * 32}) 'read)
=> ((blue a (read)))
```
"""


def invoke(mode, args, observe=False):
    env = dict(os.environ, RBEL_BUILD_MODE=mode)
    env.pop("RBEL_PLANNER_STATS", None)
    if observe:
        env["RBEL_PLANNER_STATS"] = "1"
    start = time.perf_counter()
    run = subprocess.run([LAUNCHER, *args], cwd=ROOT, env=env, capture_output=True, text=True)
    elapsed = time.perf_counter() - start
    if run.returncode or ("Building interpreter" in run.stderr and args[0] != "--eval"):
        raise RuntimeError(f"{mode} {args}\n{run.stdout[-500:]}\n{run.stderr[-1500:]}")
    lines = [s for s in run.stderr.splitlines() if s.startswith("rbel-planner ")]
    if len(lines) != int(observe):
        raise RuntimeError(f"unexpected diagnostic count for {mode} {args}: {run.stderr[-500:]}")
    stats = {}
    if observe:
        stats = {k: int(v) for k, v in (pair.split("=") for pair in lines[0].split()[1:])}
    return run.stdout.strip(), elapsed, stats


def measure(name, mode, args, observe):
    output, wall, stats = invoke(mode, args, observe)
    if name == "corpus":
        if output.splitlines()[-1:] != ["8 passed, 0 failed"]:
            raise RuntimeError(output)
        samples = {"wall": wall}
    elif name == "assembly":
        if not output.endswith("pack-assembly-checks-passed"):
            raise RuntimeError(output[-500:])
        samples = {"wall": wall}
    else:
        samples = {key: float(value) for key, value in
                   (line.split() for line in output.splitlines())}
        if not samples:
            raise RuntimeError(f"No measurements for {name}")
    if observe:
        enabled = mode in ("planner", "combined")
        if not enabled and (stats["builds"] or stats["indexed_probes"]):
            raise RuntimeError(f"Unexpected indexing in {mode}: {stats}")
        if name == "control":
            n = stats["candidates"]
            if (n != 101 or stats["disabled"] != n * (not enabled)
                    or stats["builds"] != n * enabled
                    or stats["skipped_cells"] != 1153 * n * enabled
                    or stats["indexed_probes"] != 37 * n * enabled):
                raise RuntimeError(f"Control failed in {mode}: {stats}")
    return samples, stats


def compare(rounds, fixture):
    jobs = {
        "control": ["--benchmark", fixture],
        "corpus": ["test", "--dir", str(HERE.relative_to(ROOT))],
        "graph": ["--benchmark", "areas/rbel/benchmark-graph-micro.rbel.md"],
        "echo": ["--benchmark", ECHO + ".rbel.md"],
        "conjunction": ["--benchmark", ECHO + "-conjunction.rbel.md"],
        "turns": ["--benchmark", ECHO + "-turns.rbel.md"],
        "assembly": ["projects/cwp-launch/tests/pack-assembly.rbel.md"],
    }
    for mode in MODES:
        invoke(mode, ["--eval", "t"])
    report = {}
    print("Median ms (wall includes launcher, other rows per call)", *MODES, flush=True)
    for name, args in jobs.items():
        entries = report[name] = {}
        for mode in MODES:
            values, stats = measure(name, mode, args, True)
            if entries and values.keys() != entries["baseline"]["seconds"].keys():
                raise RuntimeError(f"Different benchmark IDs in {name} {mode}")
            entries[mode] = {"stats": stats, "seconds": {k: [] for k in values}}
        for i in range(rounds):
            offset = i % len(MODES)
            for mode in MODES[offset:] + MODES[:offset]:
                values, _ = measure(name, mode, args, False)
                samples = entries[mode]["seconds"]
                if values.keys() != samples.keys():
                    raise RuntimeError(f"Benchmark IDs changed in {name} {mode}")
                for key, value in values.items():
                    samples[key].append(value)
        for key in entries["baseline"]["seconds"]:
            print(f"{name}/{key}", *(f"{statistics.median(e['seconds'][key])*1000:.5f}"
                                     for e in entries.values()), flush=True)
        print(name, "combined", entries["combined"]["stats"], flush=True)
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rounds", default=4, type=int)
    parser.add_argument("--output", type=Path, required=True)
    options = parser.parse_args()
    if options.rounds < 1:
        parser.error("Specify at least one round")
    with tempfile.TemporaryDirectory(dir=ROOT) as folder:
        path = Path(folder) / "control.rbel.md"
        path.write_text(control())
        results = compare(options.rounds, str(path.relative_to(ROOT)))
    def version(*cmd):
        return subprocess.check_output(cmd, cwd=ROOT, text=True).strip()
    options.output.write_text(json.dumps({
        "revision": version("git", "rev-parse", "HEAD"),
        "changes": version("git", "status", "--short"),
        "rustc": version("rustc", "--version"),
        "platform": platform.platform(), "rounds": options.rounds,
        "workloads": results,
    }, indent=2) + "\n")
