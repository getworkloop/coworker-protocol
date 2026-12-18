"""Shared operations for the RBel performance runner. Run from the repository root."""
from concurrent.futures import ThreadPoolExecutor, as_completed
import hashlib
import json
import os
import platform
from pathlib import Path
import secrets
import subprocess
from time import monotonic

PROJECT = Path("areas/performance/projects/rbel-performance")
BOOTSTRAP = Path("coworkers/rbel-bootstrap")
MICRO = Path("areas/rbel/benchmark-json-decode-micro.rbel.md")
NOTIFICATION = Path("areas/rbel/benchmark-json-decode.rbel.md")
SCHEMA = PROJECT / "benchmarks/thread-start.rbel.md"
PLAIN = PROJECT / "benchmarks/thread-start-plain.rbel.md"
SCALING = PROJECT / "benchmarks/decode-scaling.rbel.md"
STRINGS = PROJECT / "benchmarks/string-costs.rbel.md"
FOCUS = (MICRO, NOTIFICATION, SCHEMA, PLAIN, SCALING, STRINGS)


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def save(path, data):
    temp = path.with_suffix(path.suffix + ".partial")
    temp.write_text(json.dumps(data, indent=2, sort_keys=True, allow_nan=False) + "\n")
    temp.replace(path)


def output(*argv):
    return subprocess.check_output(argv, text=True).strip()


def git(*args):
    return output("git", *args)


def checkout():
    require(not git("status", "--porcelain"), "Commit or set aside checkout changes first")
    return {"commit": git("rev-parse", "HEAD"), "tree": git("rev-parse", "HEAD^{tree}")}


def toolchain():
    overrides = ("RBEL_AOT_DISABLE", "RBEL_FUNCTION_PROFILE", "RBEL_OBSERVE_DIR", "RBEL_TRACE")
    require(not any(k in os.environ for k in overrides),
            "Remove evaluator overrides for reference measurements")
    mode = os.environ.get("RBEL_BUILD_MODE") or "pgo"
    require(mode in ("combined", "pgo"), "Reference measurements require combined or pgo")
    # Local cache identity separates hosts with identical CPU and compiler strings.
    token = Path.home() / ".cache/coworker-protocol/rbel-reference"
    token.parent.mkdir(parents=True, exist_ok=True)
    if not token.exists():
        with token.open("xb") as stream:
            stream.write(secrets.token_bytes(32))
    require(token.stat().st_size == 32, "Invalid local reference identity")
    return {"rustc": output("rustc", "-vV"), "lock": digest(Path("flake.lock")),
            "system": platform.system(), "machine": platform.machine(), "build": mode,
            "reference": digest(token)}


def check_power():
    if os.uname().sysname == "Darwin":
        require("AC Power" in output("pmset", "-g", "batt"), "Reference machine is off AC power")


def run(log, *argv):
    print("Running", *argv, flush=True)
    env = None
    if argv[0] == BOOTSTRAP / "build.sh" and (BOOTSTRAP / "cache_images.py").is_file():
        # Keep cached images next to this group of runs, outside the measured
        # output directory. A private environment keeps concurrent jobs independent.
        env = os.environ.copy()
        env.setdefault("RBEL_IMAGE_CACHE", str(log.absolute().parent.parent / ".rbel-images"))
    with log.open("x") as stream:
        subprocess.run(argv, stdout=stream, stderr=subprocess.STDOUT, check=True, env=env)


def prepare(tasks, jobs, durations):
    """Run independent, untimed work. Join all workers even on failure."""
    require(jobs in (1, 2, 3), "Choose one to three preparation jobs")

    def timed(task):
        start = monotonic()
        value = task()
        return value, round(monotonic() - start, 3)

    results = {}
    with ThreadPoolExecutor(max_workers=jobs) as pool:
        pending = {pool.submit(timed, task): name for name, task in tasks.items()}
        try:
            for future in as_completed(pending):
                name = pending[future]
                results[name], durations[name] = future.result()
        finally:
            for future in pending:
                future.cancel()
    return results


def build_native(out):
    run(out / "build.log", BOOTSTRAP / "build.sh", out / "native")
    return digest(out / "native")


def check_build(root, record, info):
    """Check a saved native build against the reference environment, even offline."""
    commit = record["commit"]
    require(len(commit) == 40 and all(ch in "0123456789abcdef" for ch in commit)
            and git("rev-parse", commit + "^{tree}") == record["tree"], f"Tree mismatch in {root}")
    require(info.get("reference") and info["build"] in ("combined", "pgo") and record["toolchain"] == info,
            f"Host or toolchain mismatch in {root}")
    require(digest(root / "native") == record["native_sha256"] and
            digest(root / "suite.txt") == record["suite_sha256"], f"Binary or suite changed in {root}")
