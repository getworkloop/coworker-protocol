"""Get the exact tested change and native log without checking out PR code."""
import argparse
import json
from pathlib import Path
import re
import subprocess

REPO = "getworkloop/coworker-protocol"


def api(path):
    command = ["gh", "api", f"repos/{REPO}/actions/{path}"]
    # Newer gh versions require explicit consent for ANSI in captured logs.
    # Keep the bytes off the terminal. Older versions lack this flag.
    if path.endswith("/logs") and b"--allow-escape-sequences" in subprocess.check_output(
            ["gh", "api", "--help"]):
        command.append("--allow-escape-sequences")
    return subprocess.check_output(command)


def revisions(log, head):
    checkout = log.split("##[group]Removing auth", 1)[0]
    match = re.search(r"HEAD is now at ([a-f0-9]+) Merge ([a-f0-9]{40}) into ([a-f0-9]{40})", checkout)
    sha = re.search(r"git log -1 --format=%H\n\S+ ([a-f0-9]{40})\b", checkout)
    if not match or not sha or match[2] != head or not sha[1].startswith(match[1]):
        raise ValueError("No matching PR merge checkout")
    return match[3], sha[1]


def extract_suite(log, directory):
    """Read framed catalog rows and runner output from a timestamped Actions job."""
    cases, rows = [], []
    for line in log.decode(errors="replace").splitlines():
        line = re.sub(r"^\d{4}-\d\d-\d\dT\S+Z ", "", line)
        if line.startswith("RBEL_CASE "):
            cases.append(json.loads(line.removeprefix("RBEL_CASE ")))
        elif line.startswith(("test ~@/", "batch time: ")) or re.fullmatch(r"\d+ passed, \d+ failed", line):
            rows.append(line)
    if cases or rows:
        if not cases or not rows:
            raise ValueError("Missing catalog or test output")
        (directory / "catalog.json").write_text(json.dumps(cases))
        (directory / "suite.log").write_text("\n".join(rows) + "\n")
    else:
        # Replays of runs from before the unified runner.
        (directory / "suite.log").write_bytes(log)


def candidate_catalog(merge):
    # Read fences as data. Neither the interpreter nor any PR file is executed
    # on the scoring runner. The PR runner verifies all references independently.
    files = subprocess.check_output(["git", "ls-tree", "--name-only", merge, "areas/rbel/"], text=True)
    cases = []
    for path in files.splitlines():
        if not re.fullmatch(r"areas/rbel/test-[\w.-]+\.rbel\.md", path):
            continue
        doc = subprocess.check_output(["git", "show", f"{merge}:{path}"], text=True)
        for match in re.finditer(r"^```rbel example=([\w-]+)\n(.*?)^```$", doc, re.M | re.S):
            name, body = match.groups()
            prose = doc[:match.start()].rstrip().split("\n\n")[-1]
            cases.append(dict(ref=f"~@/{path}#{name}", name=name, example=body,
                              description=" ".join(line.strip() for line in prose.splitlines())))
    if not cases:
        raise ValueError("Missing RBel catalog")
    return cases


def candidate(run, directory):
    pr, = run["pull_requests"]
    if pr["base"]["ref"] != "main" or pr["head"]["sha"] != run["head_sha"]:
        raise ValueError("Expected current PR targeting main")
    depth = ["--depth=2"] if subprocess.check_output(["git", "rev-parse", "--is-shallow-repository"]).strip() == b"true" else []
    subprocess.run(["git", "fetch", "--no-tags", *depth, "origin",
                    f"refs/pull/{int(pr['number'])}/merge"], check=True)
    merge, base, head = subprocess.check_output(
        ["git", "rev-list", "--parents", "-1", "FETCH_HEAD"], text=True).split()
    if head != run["head_sha"] or base != pr["base"]["sha"]:
        raise ValueError("PR changed during selection")
    (directory / "catalog.json").write_text(json.dumps(candidate_catalog(merge)))
    (directory / "merge").write_text(merge)
    return base, merge


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("run", type=int)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--checks", action="store_true")
    parser.add_argument("--pick", action="store_true")
    parser.add_argument("--current", action="store_true", help="Use current references for historical Rust logs")
    args = parser.parse_args()
    path = f"runs/{args.run}"
    run = json.loads(api(path))
    if (run["event"] != "pull_request" or run["path"] != ".github/workflows/rbel-tests.yml"
            or run["head_repository"]["full_name"] != REPO):
        raise ValueError("Expected a same-repository RBel PR run")
    args.directory.mkdir(parents=True, exist_ok=True)
    if args.checks:
        if run["conclusion"] not in ("success", "failure"):
            raise ValueError("Expected completed CI")
        jobs = json.loads(api(path + "/jobs?per_page=100"))["jobs"]
        job = next(j for j in jobs if any(s["name"] in (
            "Verify PGO training checksums", "Check compiler fingerprint",
            "Run native tests", "Run RBel tests") for s in j["steps"]))
        log = api(f"jobs/{job['id']}/logs")
        base, merge = revisions(log.decode(errors="replace"), run["head_sha"])
        (args.directory / "jobs.json").write_text(json.dumps(jobs))
    elif args.pick:
        base, merge = candidate(run, args.directory)
    else:
        jobs = json.loads(api(path + "/jobs"))["jobs"]
        native, = [j for j in jobs if any(s["name"] in ("Run native tests", "Run RBel tests")
                                          and s["conclusion"] in ("success", "failure")
                                          for s in j["steps"])]
        log = api(f"jobs/{native['id']}/logs")
        base, merge = revisions(log.decode(errors="replace"), run["head_sha"])
        extract_suite(log, args.directory)
        if args.current and not (args.directory / "catalog.json").exists():
            (args.directory / "current.json").write_text(json.dumps(candidate_catalog("HEAD")))
    # Only read Git objects. Never run or import anything from the candidate.
    for sha in (base, merge):
        if subprocess.run(["git", "cat-file", "-e", sha], stderr=subprocess.DEVNULL).returncode:
            depth = ["--depth=2"] if subprocess.check_output(["git", "rev-parse", "--is-shallow-repository"]).strip() == b"true" else []
            subprocess.run(["git", "fetch", "--no-tags", *depth, "origin", sha], check=True)
    diff = subprocess.check_output(["git", "diff", "--no-ext-diff", "--no-textconv",
                                    "-U1", base, merge, "--", ".",
                                    ":!projects/rbel-performance/results/**",
                                    ":!projects/rbel-performance/experiment-log.md",
                                    ":!areas/performance/projects/rbel-performance/results/**",
                                    ":!areas/performance/projects/rbel-performance/experiment-log.md"])
    (args.directory / "change.diff").write_bytes(diff)
    print(f"PR run {args.run}: {base}..{merge}")


if __name__ == "__main__":
    main()
