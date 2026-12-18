import hashlib
import json
import re
import sys
from collections import Counter
from pathlib import Path


def unpack(snapshot):
    position = 0
    nodes = 0

    def form():
        nonlocal position, nodes
        kind = snapshot[position]
        position += 1
        nodes += 1
        if kind == "P":
            return ("pair", form(), form())
        if kind == "N":
            return ("nil",)
        end = snapshot.index(";", position)
        payload = snapshot[position:end]
        position = end + 1
        if kind == "S":
            return ("symbol", bytes.fromhex(payload).decode())
        assert kind == "C"
        return ("character", chr(int(payload, 16)))

    tree = form()
    assert position == len(snapshot)
    return tree, nodes


def string_literal(text):
    return '"' + text.replace('\\', '\\\\').replace('"', '\\"') + '"'


def prepare(value):
    kind, *parts = value
    if kind == "pair":
        return f"(join {prepare(parts[0])} {prepare(parts[1])})"
    if kind == "nil":
        return "nil"
    if kind == "symbol":
        return f"(sym {string_literal(parts[0])})"
    assert kind == "character"
    return f"(car {string_literal(parts[0])})"


directory = Path(sys.argv[1])
prepared = Path(sys.argv[2])
baseline = Path(sys.argv[3])
reference = Path(sys.argv[4])
replay = json.loads((directory / "baseline-observer-replay.json").read_text())
original = json.loads(reference.read_text())


def transcript(record):
    return [(row["phase"], row["submission"], row["output"]) for row in record["phases"]]


assert replay["completed"] and transcript(replay) == transcript(original)
grouped = {}
phase_totals = {}
for phase, line in zip(replay["phases"], (directory / "current-shapes.jsonl").read_text().splitlines(), strict=True):
    counts, intervals, snapshots = json.loads(line)
    assert counts[7] == len(intervals) == len(snapshots)
    assert counts[0] == sum(nodes for _, nodes in intervals)
    name = phase["phase"]
    group = Counter(snapshot for (_, nodes), snapshot in zip(intervals, snapshots) if nodes == 211)
    assert "" not in group
    grouped[name] = group
    phase_totals[name] = {"roots": len(snapshots), "generic_calls": counts[0],
                          "roots_211": group.total(), "distinct_211": len(group),
                          "root_sum_ns": sum(ns for ns, _ in intervals)}
bell, leave = grouped["examine_bell"], grouped["leave_crypt"]
snapshot, _ = (bell + leave).most_common(1)[0]
tree, count = unpack(snapshot)
assert count == 211
(directory / "primary-shape.txt").write_text(snapshot + "\n")
(directory / "baseline-observer-summary.json").write_text(json.dumps({
    "parent": "3234b19bb0a7ddf651c0def386fa06aa36d054b0",
    "transcript_parity": True, "provider_free_fixture": True,
    "data": "Separate shape/count replay. Root intervals are diagnostic, and exclude snapshot construction.",
    "phase_counts": phase_totals,
    "primary": {"nodes": count, "fingerprint_sha256": hashlib.sha256(snapshot.encode()).hexdigest(),
                "bell_roots": bell[snapshot], "exit_roots": leave[snapshot]},
}, indent=2) + "\n")

fixture = prepared.read_text()
fence = chr(96) * 3
fixture += f"""
## Observed 211-value miss

The input recreates the pair topology and leaf values from the most common observed root on the original #90 Dungeon moves. Argument construction runs before the timer.

{fence}rbel id=pattern-observed-211-miss example timing=closure calls=1000
(host-pattern-contains 'rbel/arguments
  {prepare(tree)})
=> nil
{fence}
"""
for document, ids in [
    ("benchmark-0-nano.rbel.md", ["vm-captured-rest-three", "vm-uncaptured-rest-three"]),
    ("benchmark-0-micro.rbel.md", ["bel-map-two-lists"]),
]:
    source = (baseline / "areas" / "rbel" / document).read_text()
    for case in ids:
        pattern = rf"^{fence}rbel id={re.escape(case)} example\b[^\n]*\n.*?^{fence}$"
        match, = re.findall(pattern, source, flags=re.M | re.S)
        fixture += "\n" + match + "\n"
(directory / "prepared-observed.rbel.md").write_text(fixture)
