"""Run from a checkout with a built rbel-log, or compare two recorded surveys."""

import argparse
import csv
import fcntl
from collections import defaultdict
from pathlib import Path
from statistics import median
import subprocess
import sys

HERE = Path(__file__).resolve().parent
NORMAL = ("controls", "inputs", "scalar", "grid", "loops", "replay", "recovery")
HEAP = (
    "heap-controls",
    "heap-inputs",
    "heap-grid",
    "heap-loops",
    "heap-retention",
    "heap-replay",
)


def run(name, binary, out):
    mode = name.removeprefix("heap-")
    args = [sys.executable, "-B"]
    if mode in ("replay", "recovery"):
        args.extend([HERE / (mode + ".py"), binary])
    else:
        args.extend([HERE / "suite.py", binary, mode])
    if name in HEAP:
        args.append("heap")
    lock = Path.home() / ".cache/coworker-protocol/rbel-measure.lock"
    lock.parent.mkdir(parents=True, exist_ok=True)
    with lock.open("a") as stream:
        fcntl.flock(stream, fcntl.LOCK_EX)
        print("Measuring", name, flush=True)
        with (out / (name + ".tsv")).open("x") as log:
            subprocess.run(args, stdout=log, check=True)


def summaries(folder, names):
    results = {}
    for name in names:
        groups = defaultdict(lambda: defaultdict(list))
        with (folder / (name + ".tsv")).open() as f:
            for row in csv.DictReader(f, delimiter="\t"):
                if "source" in row:
                    key = "replay/" + row["source"] + "/" + row["rows"]
                elif "stage" in row:
                    key = row["stage"]
                else:
                    key = row["op"] + "/" + row["x"]
                groups[key][int(row["pass"])].append(row)
        if not groups:
            raise ValueError("Empty set " + name)
        for key, passes in groups.items():
            if set(passes) != {1, 2, 3}:
                raise ValueError("Incomplete passes " + key)
            values = defaultdict(list)
            timeouts = 0
            for rows in passes.values():
                tail = rows[-1]
                timed_out = tail.get("status") == "timeout"
                expected = {
                    "controls": 32,
                    "heap-controls": 32,
                    "loops": 32,
                    "heap-loops": 32,
                    "heap-retention": 18,
                    "inputs": 2,
                    "heap-inputs": 2,
                    "grid": 2,
                    "heap-grid": 2,
                }.get(name, 1)
                completed = rows[:-1] if timed_out else rows
                if len(rows) > expected or (not timed_out and len(rows) != expected):
                    raise ValueError("Bad observation count " + key)
                if any(r.get("status", "ok") != "ok" for r in completed):
                    raise ValueError("Bad observations " + key)
                if "batch" in tail:
                    labels = [str(j) for j in range(1, len(rows) + 1)]
                    # A timeout records the numeric attempt, even for clear.
                    if name == "heap-retention" and not timed_out:
                        labels[-1] = "clear"
                    if [r["batch"] for r in rows] != labels:
                        raise ValueError("Bad batch sequence " + key)
                if timed_out:
                    timeouts += 1
                    continue
                if name == "heap-retention":
                    values["growth_bytes"].append(
                        sum(int(r["live"]) for r in rows[2:-1])
                    )
                    values["clear_bytes"].append(int(tail["live"]))
                elif name in ("loops", "heap-loops", "controls", "heap-controls"):
                    for k in ("ms", "calls", "requested"):
                        if tail[k] != "-":
                            values[k].append(sum(float(r[k]) for r in rows))
                else:
                    for k in (
                        "ms",
                        "calls",
                        "requested",
                        "result_ms",
                        "peak_MiB",
                        "read_calls",
                        "read_requested",
                        "serve_requested",
                    ):
                        if k == "peak_MiB" and name in HEAP:
                            continue
                        if tail.get(k, "-") != "-":
                            values[k].append(float(tail[k]))
            results[name, key] = {
                "timeouts": timeouts,
                **{k: round(median(v), 3) for k, v in values.items() if len(v) >= 2},
            }
    return results


def save_baseline(path, results):
    keys = sorted({k for row in results.values() for k in row})
    with path.open("x") as f:
        writer = csv.DictWriter(
            f, fieldnames=["series", "case", *keys], delimiter="\t", lineterminator="\n"
        )
        writer.writeheader()
        for (series, case), row in sorted(results.items()):
            writer.writerow(dict(series=series, case=case, **row))


def load_baseline(path, names):
    if path.is_dir():
        return summaries(path, names)
    out = {}
    with path.open() as f:
        for row in csv.DictReader(f, delimiter="\t"):
            name, case = row.pop("series"), row.pop("case")
            if name in names:
                out[name, case] = {k: float(v) for k, v in row.items() if v}
    if set(name for name, _ in out) != set(names):
        raise ValueError("Missing baseline series")
    return out


def compare(base, new):
    issues = []
    for case, b in base.items():
        a = new.get(case)
        if not a:
            issues.append((case, "missing case"))
            continue
        if a["timeouts"] > b["timeouts"]:
            issues.append((case, "more timeouts", b["timeouts"], a["timeouts"]))
        # Clearing also releases two warmup batches. A compact value may
        # need much less space in both phases than the reference did.
        if "clear_bytes" in b:
            retained = a.get("growth_bytes", 0) + a.get("clear_bytes", 0)
            previous = b["growth_bytes"] + b["clear_bytes"]
            if retained >= max(1048576, 5 * previous):
                issues.append((case, "bytes after clear", previous, retained))
        for k, v in b.items():
            if k == "timeouts":
                continue
            if k not in a:
                issues.append((case, "missing metric", k))
                continue
            if k == "clear_bytes":
                continue
            floor = (
                50
                if k.endswith("ms")
                else 1048576
                if k.endswith("bytes") or "requested" in k
                else 1
            )
            if a[k] >= max(floor, 5 * v):
                issues.append((case, k, v, a[k]))
    return issues


def selected_sets(args):
    if not (args.standard or args.measured):
        return args.sets or NORMAL + HEAP
    available = (NORMAL if args.standard else ()) + (HEAP if args.measured else ())
    for name in args.sets or ():
        if name not in available:
            raise ValueError("Missing binary for " + name)
    return args.sets or available


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--baseline", type=Path, default=HERE / "baseline.tsv")
    parser.add_argument("--save", type=Path)
    parser.add_argument("--standard", type=Path)
    parser.add_argument("--measured", type=Path)
    parser.add_argument("--sets", nargs="+", choices=NORMAL + HEAP)
    args = parser.parse_args(argv)
    try:
        names = selected_sets(args)
    except ValueError as error:
        parser.error(str(error))
    if args.standard or args.measured:
        args.output.mkdir(exist_ok=False, parents=True)
        Path("tmp").mkdir(exist_ok=True)
        for name in names:
            binary = args.measured if name in HEAP else args.standard
            run(name, binary.resolve(), args.output)
    base = load_baseline(args.baseline, names)
    new = summaries(args.output, names)
    if args.save:
        save_baseline(args.save, new)
    issues = compare(base, new)
    print(
        len(new),
        "cases,",
        sum(d["timeouts"] for d in new.values()),
        "timeouts,",
        len(issues),
        "regression flags",
    )
    for item in issues:
        print(*item)
    return int(bool(issues))


if __name__ == "__main__":
    sys.exit(main())
