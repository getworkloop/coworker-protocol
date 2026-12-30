"""Measure one continuous durable Echo conversation and verify it after restart."""
import argparse
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import statistics
import subprocess
import time

ROOT = Path(__file__).resolve().parents[4]
PROJECT = ROOT / "projects/echo"
ASK = """(ask 'echo "hello")"""
STATE = "(let (checkpoint rows receipts . indexes) (cwr/get--graph-state runner/graph) (list checkpoint (length receipts)))"


def check(actual, expected):
    if actual != expected:
        raise RuntimeError(f"Expected {expected[:120]!r}, got {actual[:120]!r} "
                           f"({len(actual)} characters)")


def run(args):
    out = args.out.resolve()
    out.mkdir(parents=True)
    db = out / "conversation.sqlite"
    cmd = ([args.host.resolve(), "--project", PROJECT, db] if args.host else
           [ROOT / "coworkers/bin/rbel", "run", PROJECT])
    env = dict(os.environ, RBEL_LOG=str(db))
    info = {
        "command": list(map(str, cmd)), "turns": args.turns, "ask": ASK,
        "executable_sha256": hashlib.sha256(cmd[0].read_bytes()).hexdigest(),
        "build_mode_env": env.get("RBEL_BUILD_MODE"), "machine": platform.platform(),
        "revision": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT,
                                            text=True).strip(),
    }
    (out / "run.json").write_text(json.dumps(info, indent=2) + "\n")
    times = []
    with (out / "turns.csv").open("w", newline="") as f, (out / "stderr.log").open("w") as log:
        writer = csv.writer(f)
        writer.writerow(["turn", "ask_ms", "rss_kib", "sqlite_bytes"])
        with subprocess.Popen(cmd, cwd=ROOT, env=env, text=True, stderr=log,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE) as proc:
            def ask(form):
                print(form, file=proc.stdin, flush=True)
                return proc.stdout.readline()

            try:
                check(ask("(coworkers)"), "=> (echo mirror)\n")
                for turn in range(1, args.turns + 1):
                    start = time.perf_counter_ns()
                    result = ask(ASK)
                    ms = (time.perf_counter_ns() - start) / 1e6
                    check(result, '=> "HELLO"\n')
                    times.append(ms)
                    rss = ""
                    if turn in (1, 10, 20, args.turns) or turn % 100 == 0:
                        rss = int(subprocess.check_output(["ps", "-o", "rss=", "-p", str(proc.pid)]))
                        print(f"turn {turn}: {ms:.3f} ms, {rss} KiB RSS", flush=True)
                    writer.writerow([turn, ms, rss, db.stat().st_size])
                    f.flush()
                proc.stdin.close()
                check(proc.stdout.read(), "")
                if proc.wait():
                    raise RuntimeError(f"Echo exited with status {proc.returncode}")
            finally:
                if proc.poll() is None:
                    proc.kill()

        print("Checking durable state after restart", flush=True)
        restored = subprocess.check_output(cmd, cwd=ROOT, env=env, text=True, stderr=log,
                                           input=STATE + "\n(history)\n")
        history = " ".join(['(console "hello") (echo "HELLO")'] * args.turns)
        check(restored, f"=> ({1 + 3 * args.turns} {3 * args.turns})\n=> ({history})\n")

    summary = {"checked_turns": len(times), "restart_verified": True,
               "total_ms": sum(times), "median_ms": statistics.median(times),
               "max_ms": max(times), "over_35_ms": sum(ms > 35 for ms in times)}
    (out / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps(summary))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--turns", type=int, default=1000)
    parser.add_argument("--out", type=Path, required=True, help="New directory for evidence and log")
    parser.add_argument("--host", type=Path, help="Use this prebuilt rbel-log instead of rbel run")
    args = parser.parse_args()
    if args.turns < 1:
        parser.error("--turns must be positive")
    run(args)
