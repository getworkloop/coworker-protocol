"""Exchange exact, ordered test selections between trusted scoring and PR execution."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time

from prepare import api, REPO
from shadow import select


def git(*args):
    return subprocess.check_output(["git", *args], text=True).strip()


def references(cases):
    refs = sorted(case["ref"] for case in cases)
    if not refs or len(set(refs)) != len(refs):
        raise ValueError("Empty or duplicate catalog")
    return refs


def digest(refs):
    return hashlib.sha256(json.dumps(refs).encode()).hexdigest()


def publish(directory):
    refs = references(json.loads((directory / "catalog.json").read_text()))
    plan = json.loads((directory / "report.json").read_text())
    if plan["fallback"] or set(plan["choices"]) != set(refs):
        print("No complete prediction. Run every test.")
        return
    selected = set(select(refs, plan))
    print("JEV_PLAN", json.dumps(dict(sha=(directory / "merge").read_text(),
          catalog=digest(refs), bits="".join("1" if ref in selected else "0" for ref in refs),
          seconds=plan["seconds"], cost=plan["cost"])))


def decision(refs, plan, sha):
    bits = plan["bits"]
    if (plan["sha"] != sha or plan["catalog"] != digest(refs)
            or len(bits) != len(refs) or not re.fullmatch("[01]+", bits) or "1" not in bits):
        raise ValueError("Incomplete or stale selection")
    choices = {ref: "run" if bit == "1" else "skip" for ref, bit in zip(refs, bits)}
    return select(refs, dict(choices=choices, fallback=None))


def record(run, job_name, marker):
    jobs = json.loads(api(f"runs/{run}/jobs"))["jobs"]
    job, = [j for j in jobs if j["name"] == job_name and j["conclusion"] == "success"]
    log = api(f"jobs/{job['id']}/logs").decode(errors="replace")
    row, = re.findall(r"^\S+ " + marker + r" (\{.*\})$", log, re.M)
    return json.loads(row)


def lookup(job_name="replay", marker="JEV_PLAN"):
    # Only main's workflow_run job can supply a selection. A rerun, timeout,
    # missing log or a different merge revision always means the full suite.
    runs = json.loads(api("workflows/jev-shadow.yml/runs?event=workflow_run&branch=main&per_page=100"))
    title = "Jev requested " + os.environ["GITHUB_RUN_ID"]
    run, = [r for r in runs["workflow_runs"] if r["display_title"] == title
            and r["event"] == "workflow_run" and r["head_branch"] == "main"
            and r["conclusion"] == "success"]
    return record(run["id"], job_name, marker)


def verify_native(cases, registry):
    # Compare the runner's discovered bindings with the compiled harness.
    # Descriptions and document order do not affect which Rust tests run.
    prefix = "~@/areas/rbel/test-native.rbel.md#"
    actual = sorted((case["ref"][len(prefix):], case["example"].strip())
                    for case in cases if case["ref"].startswith(prefix))
    blocks = re.findall(r"^```rbel example=([\w-]+)\n(.*?)^```$", registry, re.M | re.S)
    expected = sorted((name, body.strip()) for name, body in blocks)
    if not expected or registry.count("```") != 2 * len(expected) or actual != expected:
        raise ValueError("Registry changed")


def pick(refs, runner, cases):
    if (os.getenv("GITHUB_EVENT_NAME") != "pull_request" or os.getenv("JEV_ACTIVE") != "true"
            or os.getenv("GITHUB_RUN_ATTEMPT") != "1"):
        return refs, {}
    try:
        plan = lookup()
        selected = decision(refs, plan, git("rev-parse", "HEAD"))
        # Filtering must never bypass the real runner's native coverage check.
        registry = subprocess.check_output([runner, "test", "--register-native"], text=True)
        verify_native(cases, registry)
        return selected, plan
    except Exception as error:
        print(f"Jev unavailable ({type(error).__name__}). Running the full suite.")
        return refs, {}


def summary(message):
    print(message, flush=True)
    if os.getenv("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a") as f:
            print(message, file=f)


def compare_main(result, refs, failed):
    try:
        prs = subprocess.check_output(["gh", "api", f"repos/{REPO}/commits/{os.environ['GITHUB_SHA']}/pulls"])
        pr, = [p for p in json.loads(prs) if p["merged_at"]]
        runs = json.loads(api(f"workflows/rbel-tests.yml/runs?event=pull_request&head_sha={pr['head']['sha']}"))
        run = next(r for r in runs["workflow_runs"] if r["conclusion"] == "success")
        prior = record(run["id"], "Run native suite and compiler checks", "JEV_RESULT")
        if prior["tree"] != result["tree"] or prior["catalog"] != result["catalog"]:
            raise ValueError("Different trees")
        skipped = {ref for ref, bit in zip(refs, prior["bits"], strict=True) if bit == "0"}
        delta = result["elapsed"] - prior["elapsed"]
        summary(f"PR #{pr['number']} skipped {len(skipped)} tests. Missed failures: "
                f"{len(skipped & failed)}. Full minus PR suite time: {delta:.1f}s.")
    except Exception:
        summary("No matching PR measurement for this main tree.")


def run(runner):
    cases = json.loads(subprocess.check_output([runner, "test", "--catalog"]))
    refs = references(cases)
    selected, plan = pick(refs, runner, cases)
    if len(selected) == len(refs):
        for case in cases:
            print("RBEL_CASE", json.dumps(case))
    summary(f"Running {len(selected)}/{len(refs)} tests. Jev decision time: "
            f"{plan.get('seconds', 0)}s. Reported cost: {plan.get('cost', 'unavailable')}.")
    start = time.monotonic()
    proc = subprocess.run([runner, "test", *([] if len(selected) == len(refs) else selected)],
                          stdout=subprocess.PIPE, text=True, env={k:v for k,v in os.environ.items() if k != "GH_TOKEN"})
    elapsed = round(time.monotonic() - start, 2)
    print("\n" + proc.stdout, flush=True)
    rows = re.findall(r"^test (.+?) \.\.\. (ok|FAILED) \(", proc.stdout, re.M)
    if sorted(name for name, _ in rows) != selected:
        raise SystemExit("Test results differ from the requested selection")
    ran = set(selected)
    result = dict(tree=git("rev-parse", "HEAD^{tree}"), catalog=digest(refs), elapsed=elapsed,
                  bits="".join("1" if ref in ran else "0" for ref in refs))
    print("JEV_RESULT", json.dumps(result))
    summary(f"Suite wall time: {elapsed}s.")
    failed = {name for name, status in rows if status == "FAILED"}
    if os.getenv("GITHUB_EVENT_NAME") == "push":
        compare_main(result, refs, failed)
    return proc.returncode or int(bool(failed))


if __name__ == "__main__":
    if sys.argv[1] == "publish":
        publish(Path(sys.argv[2]))
    else:
        sys.exit(run(sys.argv[1]))
