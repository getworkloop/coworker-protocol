"""Measure completed check executions without affecting selection or merge status."""
from datetime import datetime
import json
import os
from pathlib import Path
import re
import subprocess

from active import digest, summary, record
from prepare import api, REPO

NAMES = json.loads((Path(__file__).resolve().parents[2] / "infra/github/ci.json").read_text())["jobs"]
CONSUMERS = ("terraform", "native-suite", "documents", "actions", "reference-behavior")


def seconds(start, end):
    a, b = (datetime.fromisoformat(t.replace("Z", "+00:00")) for t in (start, end))
    return int((b - a).total_seconds())


def jobs_for(run):
    path = f"runs/{run['id']}/attempts/{run['run_attempt']}/jobs?per_page=100"
    return {job["name"]: job for job in json.loads(api(path))["jobs"]}


def gate_time(run, jobs):
    gate = jobs.get(NAMES["native-tests"], {})
    if gate.get("conclusion") == "success" and run["run_attempt"] == 1:
        return seconds(run["created_at"], gate["completed_at"])


def evidence(job):
    step, = [s for s in job["steps"] if s["name"] == "Select PR checks"]
    if step["conclusion"] != "success":
        return {"mode": "fallback" if step["conclusion"] == "failure" else "inactive"}
    log = api(f"jobs/{job['id']}/logs").decode(errors="replace")
    line, = re.findall(r"^\S+ JEV_CHECK_USE (\{.*\})\r?$", log, re.M)
    return json.loads(line)


def observe(run, jobs, catalog, read=evidence):
    modes, trees, omitted = {}, set(), set()
    fingerprint = digest(catalog)
    for key in CONSUMERS:
        try:
            job = jobs[NAMES[key]]
            row = read(job)
            mode = row["mode"]
            if mode in ("inactive", "fallback") and "tree" not in row:
                modes[key] = mode
                continue
            if row["catalog"] != fingerprint or mode not in ("prediction", "fallback", "policy"):
                raise ValueError("Incompatible evidence")
            trees.add(row["tree"])
            steps = {}
            for step in job["steps"]:
                if step["conclusion"] not in ("success", "skipped"):
                    break  # Subsequent steps could have skipped because the job failed.
                steps[step["name"]] = step["conclusion"]
            for group, _, policy, *labels in catalog:
                present = [steps.get(label) for label in labels if label != "Run native tests"]
                if (mode == "prediction" and group in row["skipped"] and policy != "always"
                        and present and all(status == "skipped" for status in present)):
                    omitted.add(group)
            modes[key] = mode
        except (KeyError, ValueError, TypeError, subprocess.CalledProcessError):
            modes[key] = "unknown"
    if "unknown" in modes.values() or len(trees) > 1:
        status = "unknown"
    elif "fallback" in modes.values():
        status = "partial_fallback" if "prediction" in modes.values() else "fallback"
    elif "prediction" in modes.values():
        status = "selective" if omitted else "all_selected"
    else:
        status = "policy" if "policy" in modes.values() else "inactive"
    return dict(status=status, pr_run=run["id"], pr_gate_seconds=gate_time(run, jobs),
                tree=next(iter(trees)) if len(trees) == 1 else None,
                modes=modes, skipped=sorted(omitted),
                fallback_jobs=list(modes.values()).count("fallback"),
                prediction_jobs=list(modes.values()).count("prediction"))


def compare(pr, run, jobs, catalog, tree):
    if not tree or pr["tree"] != tree:
        raise ValueError("Different source trees")
    main_time = gate_time(run, jobs)
    delta = None if None in (pr["pr_gate_seconds"], main_time) else main_time - pr["pr_gate_seconds"]
    states = {s["name"]: s["conclusion"] for j in jobs.values() for s in j["steps"]}
    missed, unknown = [], []
    for key, _, _, *labels in catalog:
        if key not in pr["skipped"]:
            continue
        results = [states.get(label) for label in labels if label != "Run native tests"]
        if "failure" in results:
            missed.append(key)
        elif not results or any(status != "success" for status in results):
            unknown.append(key)
    return dict(pr, main_run=run["id"], main_gate_seconds=main_time, gate_delta_seconds=delta,
                missed=missed, unverified=unknown)


def repo(path):
    return json.loads(subprocess.check_output(["gh", "api", f"repos/{REPO}/{path}"]))


def report(run, catalog):
    jobs = jobs_for(run)
    if run["event"] == "pull_request":
        return observe(run, jobs, catalog)
    sha = run["head_sha"]
    matches = [p for p in repo(f"commits/{sha}/pulls") if p["merge_commit_sha"] == sha and p["merged_at"]]
    if len(matches) != 1:
        return dict(main_run=run["id"], unmatched=True)
    merged, = matches
    tree = repo(f"git/commits/{sha}")["tree"]["sha"]
    head = merged["head"]["sha"]
    path = f"workflows/rbel-tests.yml/runs?event=pull_request&head_sha={head}&per_page=100"
    for candidate in json.loads(api(path))["workflow_runs"]:
        if (candidate["head_sha"] != head or (candidate.get("head_repository") or {}).get("full_name") != REPO
                or candidate["status"] != "completed" or candidate["run_attempt"] != 1):
            continue
        pr = observe(candidate, jobs_for(candidate), catalog)
        if pr["tree"] == tree:
            return dict(compare(pr, run, jobs, catalog, tree), pr=merged["number"])
    return dict(main_run=run["id"], pr=merged["number"], unmatched=True)


def recent():
    """Count each PR workflow once, including those that never merged."""
    runs = json.loads(api("workflows/jev-shadow.yml/runs?event=workflow_run&per_page=100"))
    counts = {}
    seen = set()
    unavailable = 0
    for run in runs["workflow_runs"]:
        if not run["display_title"].startswith("Jev completed ") or run["conclusion"] == "skipped":
            continue
        try:
            row = record(run["id"], "check-feedback", "JEV_CHECK_FEEDBACK")
        except (ValueError, subprocess.CalledProcessError):
            unavailable += 1
            continue
        if "main_run" in row or row["pr_run"] in seen:
            continue
        seen.add(row["pr_run"])
        key = row["status"]
        counts[key] = counts.get(key, 0) + 1
    eligible = sum(counts.get(k, 0) for k in ("fallback", "partial_fallback", "selective", "all_selected"))
    print(json.dumps(dict(pr_runs=len(seen), counts=counts, unavailable_reports=unavailable,
                          eligible=eligible, full_fallback_rate=counts.get("fallback", 0) / eligible
                          if eligible else None)))


if __name__ == "__main__":
    import sys
    if sys.argv[1:] == ["--recent"]:
        recent()
        sys.exit(0)
    run_id, attempt = int(os.environ["RUN_ID"]), int(os.environ["ATTEMPT"])
    run = json.loads(api(f"runs/{run_id}/attempts/{attempt}"))
    result = report(run, json.loads(os.environ["FEEDBACK_CATALOG"]))
    print("JEV_CHECK_FEEDBACK", json.dumps(result))
    summary("### Jev check feedback")
    if result.get("unmatched"):
        summary("No completed PR with matching source and catalog. Comparison unavailable.")
    else:
        summary(f"PR run {result['pr_run']} · {result['status']} · gate seconds {result['pr_gate_seconds']} · "
                f"fallback jobs {result['fallback_jobs']} · skipped groups {result['skipped']}")
        if result["status"] == "unknown":
            summary("Incomplete PR evidence. Only confirmed skips are shown.")
        if "main_run" in result:
            summary(f"Main minus PR gate seconds {result['gate_delta_seconds']} · "
                    f"missed failures {result['missed']} · unverified {result['unverified']}")
