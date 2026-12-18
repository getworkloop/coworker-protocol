#!/usr/bin/env python3
"""Recompute observation attribution from a preserved lifetime dataset."""

import argparse
import collections
import heapq
import json
from pathlib import Path
import re


DIAGNOSTIC_LINE = re.compile(
    r"^(?:PUBLIC_LIFETIME|HOST_LIFETIME|LIFETIME_META|LIFETIME_SPANS) [^\n]*\n",
    re.MULTILINE,
)


def read_intervals(path):
    completed = []
    guards = []
    unmatched = []
    counts = collections.Counter()
    inclusive = collections.Counter()
    for line in path.read_text().splitlines():
        kind, name, start, end = line.split("\t")
        start, end = int(start), int(end)
        if kind == "pending":
            unmatched.append((name, start))
        elif kind == "guard":
            guards.append((name, start, end))
        else:
            completed.append((name, start, end))
            counts[name] += 1
            inclusive[name] += end - start
    return completed, guards, unmatched, counts, inclusive


def sweep(intervals, total):
    """Assign each segment to its latest-started active observation.

    End events precede start events at the same timestamp. Equal start times
    use input order, preserving the original analysis's tie behavior.
    """
    events = []
    for index, (_, start, end) in enumerate(intervals):
        events.extend([(start, 1, index), (end, 0, index)])
    events.sort()
    active = set()
    latest = []
    previous = 0
    times = collections.Counter()
    for timestamp, entering, index in events:
        while latest and latest[0][1] not in active:
            heapq.heappop(latest)
        label = intervals[latest[0][1]][0] if latest else "<unobserved>"
        times[label] += timestamp - previous
        previous = timestamp
        if entering:
            active.add(index)
            heapq.heappush(latest, (-intervals[index][1], index))
        else:
            active.remove(index)
    times["<unobserved>"] += total - previous
    return times


def analyze(directory):
    control = json.loads((directory / "control.json").read_text())
    profile = json.loads((directory / "profile-v2.json").read_text())
    results = []
    for baseline, diagnostic in zip(control["phases"], profile["phases"]):
        clean_output = DIAGNOSTIC_LINE.sub("", diagnostic["output"])
        source_matches = baseline["submission"] == diagnostic["submission"]
        output_matches = baseline["output"] == clean_output
        print("\nPHASE", baseline["phase"], "control", baseline["elapsed_seconds"],
              "diag", diagnostic["elapsed_seconds"], "parity", source_matches and output_matches)
        metadata = re.search(
            r"LIFETIME_META total_ns=(\d+) pending=(\d+) crossing=(\d+)",
            diagnostic["output"],
        )
        if not metadata:
            continue
        total, pending, crossing = map(int, metadata.groups())
        recorded_path = re.search(r"LIFETIME_SPANS (\S+)", diagnostic["output"]).group(1)
        # Recorded paths belong to the original scratch run. Use the preserved
        # v2 file beside this script, including when replaying another directory.
        filename = Path(recorded_path).name.replace("spans-", "spans-v2-")
        completed, guards, unmatched, counts, inclusive = read_intervals(directory / filename)
        excluded = {name for name, _ in unmatched}
        balanced = [interval for interval in completed if interval[0] not in excluded]
        times = sweep(balanced, total)
        with_guards = sweep(balanced + guards, total)
        print("META", dict(total_ms=total / 1e6, pending=pending,
                           crossing=crossing, excluded=sorted(excluded)))
        print("DEEPEST COMPLETED/BALANCED (nonoverlapping)")
        for name, nanoseconds in times.most_common(24):
            print(name, "ms", round(nanoseconds / 1e6, 3), "calls", counts[name],
                  "inclusive_ms", round(inclusive[name] / 1e6, 3))
        guard_ms = with_guards["GUARD:prepare-region"] / 1e6
        print("with guard measured ms", round(guard_ms, 3),
              "sum", sum(times.values()) / 1e6)
        print("UNMATCHED", unmatched)
        results.append(dict(
            phase=baseline["phase"], total_ms=total / 1e6, excluded=sorted(excluded),
            deepest_ms={name: value / 1e6 for name, value in times.items()},
            inclusive_ms={name: value / 1e6 for name, value in inclusive.items()},
            calls=dict(counts), guard_ms=guard_ms, parity=output_matches,
        ))
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", nargs="?", type=Path,
                        default=Path(__file__).resolve().parent,
                        help="dataset directory; defaults to the script directory")
    parser.add_argument("--output", type=Path,
                        help="JSON destination; defaults to DIRECTORY/sweep.json")
    args = parser.parse_args()
    results = analyze(args.directory)
    destination = args.output if args.output else args.directory / "sweep.json"
    destination.write_text(json.dumps(results, indent=2) + "\n")


if __name__ == "__main__":
    main()
