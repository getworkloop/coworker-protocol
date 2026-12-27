"""Bind local evidence to successful GitHub checks on the same candidate and base."""
import json
import math
import subprocess
from pathlib import Path

from .checks import DISABLED, EXAMPLES, FOCUSED
from .common import FOCUS, checkout, digest, git, output, require, save
from .pairs import workloads
from .suite import parse_suite
from . import regressions as policy

REPO = "getworkloop/coworker-protocol"
NAMES_PATH = Path(__file__).resolve().parents[3] / "infra/github/ci.json"


def required_checks(jobs):
    # Additional workflow jobs do not automatically become certification requirements.
    keys = ("terraform", "native-tests", "documents", "actions", "reference-behavior")
    names = {jobs[key] for key in keys}
    if len(names) != len(keys):
        raise ValueError("Certification requires distinct job names")
    return names


NAMES = json.loads(NAMES_PATH.read_text())
REQUIRED = required_checks(NAMES["jobs"])


def validate_local(out):
    """Recheck the decision against the saved evidence, including before reuse."""
    path = out / "local.json"
    require(digest(path) == json.loads((out / "local.sha256.json").read_text())["sha256"],
            "Local evidence changed after the run")
    local = json.loads(path.read_text())
    require(local["local_passed"] is True and local["blockers"] == [], "Local checks failed")
    require(digest(out / "suite.txt") == local["suite_sha256"], "Suite changed")
    suite = parse_suite((out / "suite.txt").read_text())
    require(local["comparison"]["new_misses"] == [] and local["recheck"]["unresolved"] == []
            and set(local["comparison"]["changes_pct"]) == suite["workloads"].keys() | {"correctness"},
            "Incomplete or blocked suite comparison")
    if "policy" in local:
        policy.validate_decision(local)
    validate_checks(local)
    return local


def validate_checks(local):
    """Check the non-regression gates independently of the timing disposition."""
    if local.get("rust_filters"):
        preflight = local["preflight"]
        require(preflight["filters"] == local["rust_filters"] and preflight["passed"] >= 1
                and preflight["tests_sha256"] == local["tests_sha256"],
                "Targeted Rust checks missing or from another build")
    native = local["native_checks"]
    require(native["focused"] >= sum(FOCUSED.values()) and native["disabled"] >= sum(DISABLED.values())
            and native["examples"] == sum(EXAMPLES.values()) and native["cli"] == 35
            and native["pty"] == 11 and native["ci"] == 6, "Incomplete native checks")
    require(local["wasm_checks"] == {"cli": 65, "json": 12, "arithmetic": 18, "dispatch": 35},
            "Incomplete Wasm comparisons")
    doc = Path(local["document"])
    require(not doc.is_absolute() and ".." not in doc.parts, "Expected repository-relative input")
    for path in {*FOCUS, doc}:
        require(local["secondary"][str(path)].keys() == workloads(path), f"Incomplete checks for {path}")
    keys = set(local["primaries"])
    require(keys and len(keys) == len(local["primaries"]) and keys == local["thresholds"].keys()
            and keys <= workloads(doc) and local["group_size"] > 0, "Invalid primary declaration")
    for key in keys:
        floor = local["thresholds"][key]
        require(math.isfinite(floor) and floor >= 2, "Invalid timing threshold")
        for stage, groups, minimum in (("screening", 5, 4), ("confirmation", 10, 8)):
            row = local[stage][key]
            require(row["groups"] == groups and minimum <= row["wins"] <= groups
                    and row["group_size"] == local["group_size"]
                    and math.isfinite(row["gain_pct"]) and row["gain_pct"] >= floor,
                    f"Failed {stage} for {key}")


def check_pr(info, local):
    require(info["state"] == "OPEN" and info["baseRefName"] == "main" and
            info["headRefOid"] == local["commit"] and info["baseRefOid"] == local["base"],
            "PR head or base differs from the measured revision")
    require(info["mergeable"] == "MERGEABLE" and info["reviewDecision"] != "CHANGES_REQUESTED",
            "Resolve merge or review blockers first")
    checks = info["statusCheckRollup"]
    required_jobs = {c["name"] for c in checks if c.get("__typename") == "CheckRun"
                     and c.get("workflowName") == NAMES["workflow"]
                     and c.get("detailsUrl", "").startswith(f"https://github.com/{REPO}/actions/runs/")}
    require(REQUIRED <= required_jobs, "Missing repository checks")
    for row in checks:
        passed = (row.get("status") == "COMPLETED" and row.get("conclusion") == "SUCCESS"
                  if row.get("__typename") == "CheckRun" else row.get("state") == "SUCCESS")
        require(passed, "A CI check has not passed")


def certify(out, pr, caller_review=None):
    require(pr > 0, "Expected a PR number")
    local_hash = digest(out / "local.json")
    local = validate_local(out)
    require("policy" in local, "Use reassess for legacy #213 evidence or verify a fresh candidate")
    if policy.needs_review(local):
        require(caller_review and caller_review.strip(),
                "Review affected callers and cite the evidence with --caller-review on certify using this same --out")
    args = [str(pr), "--repo", REPO]
    subprocess.run(["gh", "pr", "checks", *args, "--watch", "--interval", "20"], check=True)
    info = json.loads(output("gh", "pr", "view", *args, "--json",
                            "number,state,baseRefName,headRefOid,baseRefOid,mergeable,reviewDecision,statusCheckRollup"))
    require(info["number"] == pr, "Wrong PR")
    check_pr(info, local)
    require(checkout() == {"commit": local["commit"], "tree": local["tree"]} and
            git("rev-parse", "origin/main") == local["base"], "Checkout or baseline changed")
    require(digest(out / "local.json") == local_hash and digest(out / "suite.txt") == local["suite_sha256"],
            "Evidence changed while waiting for CI")
    save(out / "ci.json", info)
    record = {key: local[key] for key in ("commit", "tree", "base", "suite_sha256", "toolchain")}
    record.update(passed=True, pr=pr, local_sha256=local_hash,
                  ci_sha256=digest(out / "ci.json"))
    record.update(policy=local["policy"], caller_review=caller_review)
    save(out / "verification.json", record)
    print(f"Local and CI checks passed for PR #{pr} at {local['commit']}. Review before merging.")
