"""Measure collector costs and a second program in separate, fresh Node VMs."""

import argparse
import json
import statistics
import subprocess
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for argument in ("package", "costs_stock", "costs_candidate", "collector_stock", "collector_previous", "collector_candidate", "output"):
        parser.add_argument(argument, type=Path)
    args = parser.parse_args()
    runner = Path(__file__).with_name("first.mjs")
    rows = []

    def first(module, op, seed, next_coin):
        return json.loads(subprocess.check_output(["node", runner, args.package, module, op, str(seed), next_coin]))

    for op in ("empty", "single", "constants", "coins", "digits"):
        reference = first(args.costs_stock, op, 0, "coin")
        for _ in range(4):
            row = first(args.costs_candidate, op, 0, "coin")
            assert row["digest"] == reference["digest"], op
            rows.append({"build": "costs", **row})
    reference = first(args.collector_stock, "collect", 0, "next")
    modules = [("previous", args.collector_previous), ("candidate", args.collector_candidate)]
    for reverse in (False, True, True, False):
        for name, module in reversed(modules) if reverse else modules:
            row = first(module, "collect", 0, "next")
            assert row["digest"] == reference["digest"], name
            rows.append({"build": name, **row})
    medians = {}
    for row in rows:
        key = row["build"] + "/" + row["op"]
        medians.setdefault(key, []).append(row["ms"])
    report = {"rows": rows, "medianMs": {k: statistics.median(v) for k,v in medians.items()}}
    args.output.write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
