"""Bind local evidence to successful GitHub checks on the same candidate and base."""
import json
import subprocess

from .common import checkout, digest, git, output, require, save

REPO = "getworkloop/coworker-protocol"
REQUIRED = {"Bel reference behavior", "Native tests and compiler fingerprint",
            "GitHub Terraform configuration"}


def check_pr(info, local):
    require(info["state"] == "OPEN" and info["baseRefName"] == "main" and
            info["headRefOid"] == local["commit"] and info["baseRefOid"] == local["base"],
            "PR head or base differs from the measured revision")
    require(info["mergeable"] == "MERGEABLE" and info["reviewDecision"] != "CHANGES_REQUESTED",
            "Resolve merge or review blockers first")
    checks = info["statusCheckRollup"]
    required_jobs = {c["name"] for c in checks if c.get("__typename") == "CheckRun"
                     and c.get("workflowName") == "RBel tests"
                     and c.get("detailsUrl", "").startswith(f"https://github.com/{REPO}/actions/runs/")}
    require(REQUIRED <= required_jobs, "Missing repository checks")
    for row in checks:
        passed = (row.get("status") == "COMPLETED" and row.get("conclusion") == "SUCCESS"
                  if row.get("__typename") == "CheckRun" else row.get("state") == "SUCCESS")
        require(passed, "A CI check has not passed")


def certify(out, pr):
    require(pr > 0, "Expected a PR number")
    local_hash = digest(out / "local.json")
    local = json.loads((out / "local.json").read_text())
    require(local["local_passed"] is True and not local["blockers"], "Local checks failed")
    require(digest(out / "suite.txt") == local["suite_sha256"], "Suite changed")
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
    save(out / "verification.json", record)
    print(f"Local and CI checks passed for PR #{pr} at {local['commit']}. Review before merging.")
