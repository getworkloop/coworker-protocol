"""Validate full bench.sh reports and compare medians in their reported units."""
from decimal import Decimal
from functools import cache
import math
from pathlib import Path
import re

from .common import PROJECT, require


# Ordered as in areas/rbel/benchmark.rbel.md. Limits and buffers use the printed unit.
TIERS = {
    "0-nano": ("ns", 1_000_000, 0), "0-micro": ("µs", 1_000, 0),
    "1ms": ("ms", 1, 1), "10ms": ("ms", 10, 0), "20ms": ("ms", 20, 5),
    "100ms": ("ms", 100, 0), "1s": ("s", 1, 0), "10s": ("s", 10, 0),
    "1min": ("s", 60, 0), "long": ("s", None, 0),
}
MOVES = {"examine_bell", "leave_crypt"}
REPLAY_PHASES = MOVES | {"startup", "load_prepared_adventure"}
SECONDS = r"([0-9]+\.[0-9]+)"
MEASURE = r"([0-9]+\.[0-9]{6})"
ROW = re.compile(rf"([\w-]+) {MEASURE} \({MEASURE}–{MEASURE}\)(?: \[([a-z ]+)\])?")


def _label(tier, median):
    _, limit, buffer = TIERS[tier]
    if limit is None:
        return None
    if median < limit or (median == limit and tier not in ("0-nano", "0-micro")):
        return "meets target"
    if buffer and median <= limit + buffer:
        return "uses buffer"
    return "exceeds buffer" if buffer else "exceeds target"


def _validate(report, original):
    require(isinstance(report.get("workloads"), dict) and isinstance(report.get("correctness"), dict),
            "Incomplete suite report")
    workloads = report["workloads"]
    require(original.keys() <= workloads.keys(), f"Missing workloads: {original.keys() - workloads.keys()}")
    require("correctness" not in workloads, "Reserved workload ID: correctness")
    for name, row in {**workloads, "correctness": report["correctness"]}.items():
        require(isinstance(row, dict), f"Missing measurement: {name}")
        if name == "correctness" and "seconds" in row:
            elapsed = row["seconds"]
            require(row.keys() == {"seconds"} and type(elapsed) in (int, float)
                    and math.isfinite(elapsed) and elapsed > 0, "Invalid correctness duration")
            continue
        low, median, high = (row.get(k) for k in ("low", "median", "high"))
        require(all(type(v) in (float, int) and math.isfinite(v) for v in (low, median, high))
                and 0 < low <= median <= high, f"Invalid timing range: {name}")
        if name == "correctness":
            continue
        tier = row.get("tier")
        require(tier in TIERS and row.get("unit") == TIERS[tier][0]
                and (name not in original or tier == original[name]["tier"]), f"Invalid tier: {name}")
        require("status" in row and row["status"] == _label(tier, row["median"]),
                f"Incorrect target status: {name}")


def _parse(text):
    lines = []
    for line in text.splitlines():
        line = line.strip()
        if not line or line.startswith(("warning:", "twotwowarning:")):
            continue
        require(not line.startswith(("error:", "test result: FAILED")), f"Suite failed: {line}")
        if lines or line.startswith(("Correctness ", "Run ", "Suite median", "Target tier", "Tracking tier")):
            lines.append(line)

    require(lines, "Missing correctness measurements")
    single = re.fullmatch(rf"Correctness \(one run\): {SECONDS} s", lines[0])
    if single:
        correctness = {"seconds": float(single[1])}
        i = 1
    else:
        # Standalone and historical reports must still contain all five runs.
        runs = []
        require(len(lines) >= 6, "Missing correctness measurements")
        for n, line in enumerate(lines[:5], 1):
            match = re.fullmatch(rf"Run {n}: {SECONDS} s", line)
            require(match, f"Missing or invalid suite run {n}")
            runs.append(float(match[1]))
        summary = re.fullmatch(rf"Suite median {SECONDS} s \(range {SECONDS}–{SECONDS} s\)", lines[5])
        require(summary, "Missing or invalid suite median")
        median, low, high = map(float, summary.groups())
        require(sorted(runs)[::2] == [low, median, high], "Suite median or range disagrees with runs")
        correctness = dict(median=median, low=low, high=high)
        i = 6

    workloads = {}
    for tier, (unit, limit, _) in TIERS.items():
        heading = "Tracking" if limit is None else "Target"
        expected = f"{heading} tier {tier} (median and range, {unit}/op)"
        require(i < len(lines) and lines[i] == expected, f"Expected {expected}")
        i += 1
        if i < len(lines) and lines[i] == "No workloads assigned.":
            i += 1
            continue
        start = i
        while i < len(lines) and not lines[i].startswith(("Target tier ", "Tracking tier ")):
            match = ROW.fullmatch(lines[i])
            require(match, f"Invalid {tier} row: {lines[i]}")
            name, mid, lo, hi, status = match.groups()
            require(name not in workloads, f"Duplicate workload: {name}")
            workloads[name] = dict(median=float(mid), low=float(lo), high=float(hi),
                                   status=status, unit=unit, tier=tier)
            i += 1
        require(i > start, f"Empty or truncated tier: {tier}")
    require(i == len(lines), "Unexpected trailing suite output")
    return dict(workloads=workloads, correctness=correctness)


def _misses(workloads):
    # The runner prints 20 ms as meeting target. The Dungeon objective is strictly below.
    return {name for name, row in workloads.items()
            if row["status"] not in (None, "meets target") or (name in MOVES and row["median"] >= 20)}


@cache
def _original():
    reference = _parse((PROJECT / "results/9e40623-suite.txt").read_text())
    _validate(reference, {})
    workloads = reference["workloads"]
    require(len(workloads) == 130 and len(_misses(workloads)) == 23, "Original suite changed")
    return workloads


def parse_suite(text: str) -> dict:
    report = _parse(text)
    _validate(report, _original())
    return report


def compare_suites(base: dict, candidate: dict) -> dict:
    original = _original()
    _validate(base, original)
    _validate(candidate, original)
    before, after = base["workloads"], candidate["workloads"]
    require(before.keys() == after.keys(), f"Unmatched workloads: {before.keys() ^ after.keys()}")
    changes = {}
    for name in [*before, "correctness"]:
        if name == "correctness":
            a, b = base[name], candidate[name]
        else:
            a, b = before[name], after[name]
            require(a["tier"] == b["tier"], f"Changed tier: {name}")
        x, y = (Decimal(str(row.get("median", row.get("seconds")))) for row in (a, b))
        changes[name] = float(100 * (y - x) / x)
        require(math.isfinite(changes[name]), f"Invalid timing ratio: {name}")
    regressions = sorted(k for k, v in changes.items() if v > 10)
    old, new = _misses(before), _misses(after)
    lost = old - _misses(original)
    return {
        "passed": not (new - old or regressions),
        "new_misses": sorted(new - old), "regressions": regressions,
        "base_misses": sorted(old), "candidate_misses": sorted(new),
        "lost_before_baseline": sorted(lost & original.keys()),
        "original_counts": {"met": 107, "missed": 23,
                            "base_met": len(original.keys() - old),
                            "candidate_met": len(original.keys() - new)},
        "changes_pct": changes, "slowdowns_pct": {k: v for k, v in changes.items() if v > 0},
    }


def benchmark_documents() -> dict:
    """Map example IDs to repository-relative paths, excluding PTY replay phases."""
    root = Path("areas/rbel")
    runner = (root / "benchmark.rbel.md").read_text()
    buckets = runner.partition("buckets = {")[2].partition("\n}")[0]
    documents = {}
    for filename in re.findall(r'"(benchmark-[\w-]+\.rbel\.md)"', buckets):
        path = root / filename
        for header in re.findall(r"^```rbel[ \t]+(.+)$", path.read_text(), re.M):
            fields = header.split()
            if "example" in fields:
                ids = [f[3:] for f in fields if f.startswith("id=")]
                require(len(ids) == 1 and ids[0] and ids[0] not in documents, f"Invalid ID: {header}")
                documents[ids[0]] = str(path)
    require(_original().keys() - REPLAY_PHASES <= documents.keys(), "Missing benchmark documents")
    return documents
