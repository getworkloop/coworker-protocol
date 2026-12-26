"""Prepare disposable graph releases. Never contact a running graph."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
import signal
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

from switch import staged

ROOT = Path(__file__).resolve().parents[2]
APP = Path("projects/teamworkloop")
HOST = Path("projects/rbel-log/target/debug/rbel-log")
PATCH = Path(__file__).with_name("graph9.patch")
INPUTS = ("coworkers/rbel-bootstrap", "coworkers/rbel-host", "areas/rbel",
          "areas/cwp", "areas/cwr", "projects/rbel-log", str(APP),
          ":(exclude)coworkers/rbel-host/examples/**")
CONFIG = "profile.dev.package.rbel-host.opt-level=3"


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def disposable_env():
    return {k: v for k, v in os.environ.items()
            if not k.startswith(("RBEL_", "TEAMWORKLOOP_"))}


def exercise(args, root, log, timeout):
    # Disposable Deno rooms spawn their own store and clients.
    with subprocess.Popen(args, cwd=root, env=disposable_env(), stdout=log, stderr=subprocess.STDOUT,
                          start_new_session=True) as child:
        try:
            code = child.wait(timeout=timeout)
            if code:
                raise subprocess.CalledProcessError(code, args)
        except BaseException:
            try:
                # Give test_switch.py time to unload its transient launch agent.
                os.killpg(child.pid, signal.SIGINT)
                try:
                    child.wait(timeout=15)
                except subprocess.TimeoutExpired:
                    os.killpg(child.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            raise


def run(root, log, *args):
    print(root.name, *args, flush=True)
    output = log / (root.name + ".log")
    with output.open("a") as stream:
        print("$", *args, file=stream, flush=True)
        exercise(args, root, stream, 1800)


def build(out, name, commit, binary=None):
    root = out / name
    root.mkdir()
    with tempfile.TemporaryFile() as archive:
        subprocess.run(["git", "archive", commit], cwd=ROOT, stdout=archive, check=True)
        archive.seek(0)
        subprocess.run(["tar", "-xf", "-"], cwd=root, stdin=archive, check=True)
    if binary:
        (root / HOST).parent.mkdir(parents=True)
        shutil.copy2(binary, root / HOST)
    else:
        run(root, out, "cargo", "build", "--locked", "--manifest-path",
            "projects/rbel-log/Cargo.toml", "--config", CONFIG)
    return staged(root)


def manifest(root, commit, patch=None):
    data = dict(commit=commit, built=datetime.fromtimestamp(
        (root / HOST).stat().st_mtime, timezone.utc).isoformat(),
        binarySha256=digest(root / HOST), cwrSha256=digest(root / APP / "cwr.rbel.md"),
        patches={patch.name: digest(patch)} if patch else {})
    (root / "graph-release.json").write_text(json.dumps(data, indent=2) + "\n")
    return data


def variant(out, candidate):
    root = out / "graph9"
    shutil.copytree(candidate, root, ignore=shutil.ignore_patterns("target", "graph-release.json"))
    (root / HOST).parent.mkdir(parents=True)
    shutil.copy2(candidate / HOST, root / HOST)
    run(root, out, "git", "apply", str(PATCH))
    if digest(root / APP / "cwr.rbel.md") == digest(candidate / APP / "cwr.rbel.md"):
        raise RuntimeError("Graph 9 patch was skipped")
    return staged(root)


def replay(root, out):
    path = out / (root.name + "-replay.log")
    with path.open("w") as log:
        exercise(["deno", "run", "-A", APP / "test_replay.ts"], root, log, 3600)
    times = re.findall(r"Verified replay in (\d+) ms", path.read_text())
    if len(times) != 2:
        raise RuntimeError(f"Missing replay timings in {path}")
    return list(map(int, times))


def checks(root, out):
    for test in ("test_resume", "test_latency"):
        run(root, out, "deno", "run", "-A", str(APP / (test + ".ts")))
    run(root, out, "deno", "run", "-A", str(APP / "io.ts"), "test_interval")
    run(root, out, sys.executable, "-B", str(APP / "test_switch.py"))
    return replay(root, out)


def check_key(root):
    # Probe the worker's actual formatting expression with large synthetic IDs.
    worker = (root / APP / "cwr.rbel.md").read_text().split("(define-function worker-action ", 1)[1]
    expr = re.search(r'key (\(append "source-" .*\))\)\n', worker)[1]
    with tempfile.TemporaryDirectory() as temp:
        doc = Path(temp) / "key.rbel.md"
        doc.write_text(f"""```rbel code=client
(with (room (rbel/integer/from-text "12345") source (rbel/integer/from-text "67890"))
  (rbel/write-text {expr} rbel/stdout))
```
""")
        data = subprocess.check_output([root / HOST, Path(temp) / "log.db", doc],
                                       cwd=root, env=disposable_env(), text=True, timeout=10)
        if data != "source-12345-67890":
            raise RuntimeError("Worker key format changed")


def qualify(out, base, candidate, commit, previous):
    patched = variant(out, candidate)
    check_key(patched)
    report = {"baseline": manifest(base, previous), "standard": manifest(candidate, commit),
              "graph9": manifest(patched, commit, PATCH)}
    run(candidate, out, "cargo", "test", "--locked", "--manifest-path",
        "coworkers/rbel-host/Cargo.toml", "--lib", "--config", CONFIG, "plain_reader")
    run(candidate, out, sys.executable, "-B", "projects/rbel-log/test.py")
    report["replayMs"] = {"baseline": replay(base, out), "standard": checks(candidate, out),
                          "graph9": checks(patched, out)}
    report["state"] = "awaiting operator review"
    result = json.dumps(report, indent=2)
    (out / "report.json").write_text(result + "\n")
    print(result)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline")
    parser.add_argument("--baseline-binary", type=Path, help="verified deployed rbel-log")
    parser.add_argument("--candidate", default="origin/main")
    parser.add_argument("--prepare", type=Path, help="new output directory on Studio")
    args = parser.parse_args()
    base, head = [git("rev-parse", "--verify", "--end-of-options", rev + "^{commit}")
                  for rev in (args.baseline, args.candidate)]
    git("merge-base", "--is-ancestor", base, head)
    changes = git("diff", "--name-only", base, head, "--", *INPUTS)
    print(base, "->", head, flush=True)
    if not changes:
        print("No graph host changes")
        return
    print(changes, flush=True)
    if args.prepare:
        subprocess.run(["deno", "eval",
                        "if (!Deno.FsFile.prototype.tryLockSync) throw Error('Use fleet Deno')"],
                       check=True)
        out = args.prepare.resolve()
        out.mkdir(mode=0o700)
        candidate = build(out, "standard", head)
        baseline = build(out, "baseline", base, args.baseline_binary)
        qualify(out, baseline, candidate, head, base)


if __name__ == "__main__":
    main()
