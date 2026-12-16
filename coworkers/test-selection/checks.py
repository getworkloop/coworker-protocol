"""Publish trusted check selections, consume them on PRs, or replay completed CI."""
import argparse
from datetime import datetime
import json
import os
from pathlib import Path

import time

import active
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


def validate(catalog, plan, sha):
    selected, skipped = plan["selected"], plan["skipped"]
    expected = sorted(row[0] for row in catalog)
    if (plan["fallback"] is not None or plan["requests"] != 1
            or plan["sha"] != sha or plan["catalog"] != active.digest(catalog)
            or sorted(selected + skipped) != expected or len(set(expected)) != len(expected)):
        raise ValueError("Incomplete or stale check selection")
    for key, _, policy, *_ in catalog:
        if policy == "always" and key in skipped:
            raise ValueError("Mandatory check omitted")
        if key in selected and policy not in ("always", "optional") and policy not in selected:
            raise ValueError("Missing prerequisite")
    return set(skipped)


def resolve(catalog, evidence=None):
    # Require both parents of the proposed merge. Never filter a rerun or main.
    if (os.environ.get("GITHUB_EVENT_NAME") != "pull_request"
            or os.environ.get("GITHUB_RUN_ATTEMPT") != "1"):
        return set()
    sha, base, _ = active.git("rev-list", "--parents", "-1", "HEAD").split()
    if sha != os.environ["GITHUB_SHA"]:
        raise ValueError("Unexpected checkout")
    paths = active.git("diff", "--name-only", "-z", "--no-renames", base, sha).split("\0")
    if any(p.startswith((".github/", "config/", "coworkers/test-selection/")) for p in paths):
        return set()
    # The trusted workflow starts alongside CI. Bound the wait for its log.
    for attempt in range(7):
        try:
            plan = active.lookup("check-shadow", "JEV_CHECK_PLAN")
            break
        except ValueError:
            if attempt == 6:
                raise
            time.sleep(5)
    skipped = validate(catalog, plan, sha)
    if evidence is not None:
        evidence['mode'] = 'prediction'
    if any(p.startswith(("areas/rbel/", "coworkers/rbel-bootstrap/", "coworkers/bin/rbel",
                         "projects/cwp-launch/examples/document-edit/", "flake.")) for p in paths):
        skipped.difference_update(("native-build", "suite"))
    return skipped


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("directory", nargs="?", type=Path)
    parser.add_argument("--live", action="store_true")
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    catalog = json.loads(os.environ["CHECK_CATALOG"])
    if args.apply:
        evidence = dict(mode="policy", tree=active.git("rev-parse", "HEAD^{tree}"),
                        catalog=active.digest(catalog))
        try:
            skipped = resolve(catalog, evidence)
        except Exception as error:
            active.summary(f"Check selection unavailable ({type(error).__name__}). Running all checks.")
            evidence["mode"] = "fallback"
            skipped = set()
        print("JEV_CHECK_USE", json.dumps(dict(evidence, skipped=sorted(skipped))))
        active.summary("Skipped check groups: " + (", ".join(sorted(skipped)) or "none"))
        with open(os.environ["GITHUB_OUTPUT"], "a") as output:
            for key in sorted(skipped):
                print(f"{key}=skip", file=output)
        return
    merge = args.directory / "merge"
    jobs = [] if merge.exists() else json.loads((args.directory / "jobs.json").read_text())
    report = evaluate(catalog, (args.directory / "change.diff").read_text(errors="replace"),
                      jobs, shadow.decide if args.live else None)
    if merge.exists():
        print("JEV_CHECK_PLAN", json.dumps(dict(report, sha=merge.read_text(),
                                                catalog=active.digest(catalog))))
    else:
        print("JEV_CHECKS", json.dumps(report))


if __name__ == "__main__":
    main()
