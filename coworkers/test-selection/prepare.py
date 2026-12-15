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


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("run", type=int)
    parser.add_argument("directory", type=Path)
    args = parser.parse_args()
    path = f"runs/{args.run}"
    run = json.loads(api(path))
    if (run["event"] != "pull_request" or run["path"] != ".github/workflows/rbel-tests.yml"
            or run["head_repository"]["full_name"] != REPO):
        raise ValueError("Expected a same-repository RBel PR run")
    jobs = json.loads(api(path + "/jobs"))["jobs"]
    native, = [j for j in jobs if any(s["name"] in ("Run native tests", "Run RBel tests")
                                      and s["conclusion"] in ("success", "failure")
                                      for s in j["steps"])]
    log = api(f"jobs/{native['id']}/logs")
    base, merge = revisions(log.decode(errors="replace"), run["head_sha"])
    args.directory.mkdir(parents=True, exist_ok=True)
    extract_suite(log, args.directory)
    # Only read Git objects. Never run or import anything from the candidate.
    for sha in (base, merge):
        if subprocess.run(["git", "cat-file", "-e", sha], stderr=subprocess.DEVNULL).returncode:
            subprocess.run(["git", "fetch", "--no-tags", "origin", sha], check=True)
    diff = subprocess.check_output(["git", "diff", "--no-ext-diff", "--no-textconv",
                                    "-U1", base, merge, "--", ".",
                                    ":!projects/rbel-performance/results/**",
                                    ":!projects/rbel-performance/experiment-log.md"])
    (args.directory / "change.diff").write_bytes(diff)
    print(f"PR run {args.run}: {base}..{merge}")


if __name__ == "__main__":
    main()
