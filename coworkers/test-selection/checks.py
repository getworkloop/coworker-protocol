"""Replay a completed PR as data. No check decision affects execution."""
import argparse
from datetime import datetime
import json
import os
from pathlib import Path

import shadow


def evaluate(catalog, diff, jobs, send):
    # Only the trusted catalog and diff reach Jev. Join outcomes afterwards.
    names = {row[0]: row for row in catalog}
    if len(names) != len(catalog) or not names:
        raise ValueError("Invalid check catalog")
    labels = {key: key + ": " + row[1] for key, row in names.items()}
    plan = shadow.predict(diff, labels.values(), send)
    selected = set(shadow.select(labels.values(), plan))
    keep = {key for key, label in labels.items() if label in selected or names[key][2] == "always"}
    for key in list(keep):
        dependency = names[key][2]
        if dependency not in ("always", "optional"):
            if dependency not in names or names[dependency][2] not in ("always", "optional"):
                raise ValueError("Expected a single build prerequisite")
            keep.add(dependency)

    skipped = set(names) - keep
    failed, unknown, seen = set(), set(), set()
    seconds = 0
    for job in jobs:
        for step in job["steps"]:
            label = step["name"]
            matches = [key for key, row in names.items() if label in row[3:]]
            if len(matches) > 1:
                raise ValueError("Ambiguous step")
            if step["conclusion"] == "failure" and not matches and label != "Check results":
                unknown.add(label)
            if not matches or step["conclusion"] not in ("success", "failure"):
                continue
            key, = matches
            seen.add(key)
            if step["conclusion"] == "failure":
                failed.add(key)
            if key in skipped and step.get("started_at") and step.get("completed_at"):
                start, end = [datetime.fromisoformat(step[k].replace("Z", "+00:00"))
                              for k in ("started_at", "completed_at")]
                seconds += (end - start).total_seconds()
    return dict(selected=sorted(keep), skipped=sorted(skipped), failed=sorted(failed),
                unobserved=sorted(set(names)-seen), unmapped_failures=len(unknown),
                missed=None if plan["fallback"] else sorted(failed & skipped),
                omitted_step_seconds=seconds,
                **{k: plan[k] for k in ("requests", "fallback", "cost", "seconds")})


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("directory", type=Path)
    parser.add_argument("--live", action="store_true")
    args = parser.parse_args()
    report = evaluate(json.loads(os.environ["CHECK_CATALOG"]),
                      (args.directory / "change.diff").read_text(errors="replace"),
                      json.loads((args.directory / "jobs.json").read_text()),
                      shadow.decide if args.live else None)
    print("JEV_CHECKS", json.dumps(report))
