"""Shared operations for the RBel performance runner. Run from the repository root."""
import hashlib
import json
import os
import platform
from pathlib import Path
import secrets
import subprocess

PROJECT = Path("projects/rbel-performance")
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
    require(os.environ.get("RBEL_BUILD_MODE", "pgo") == "pgo", "Use default native PGO builds")
    # Local cache identity separates hosts with identical CPU and compiler strings.
    token = Path.home() / ".cache/coworker-protocol/rbel-reference"
    token.parent.mkdir(parents=True, exist_ok=True)
    if not token.exists():
        with token.open("xb") as stream:
            stream.write(secrets.token_bytes(32))
    require(token.stat().st_size == 32, "Invalid local reference identity")
    return {"rustc": output("rustc", "-vV"), "lock": digest(Path("flake.lock")),
            "system": platform.system(), "machine": platform.machine(), "build": "native-pgo",
            "reference": digest(token)}


def check_power():
    if os.uname().sysname == "Darwin":
        require("AC Power" in output("pmset", "-g", "batt"), "Reference machine is off AC power")


def run(log, *argv):
    print("Running", *argv, flush=True)
    with log.open("x") as stream:
        subprocess.run(argv, stdout=stream, stderr=subprocess.STDOUT, check=True)


def build_native(out):
    run(out / "build.log", BOOTSTRAP / "build.sh", out / "native")
    return digest(out / "native")
