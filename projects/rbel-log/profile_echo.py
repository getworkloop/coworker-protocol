"""Run in the repository development shell. Output measurements in ms as CSV."""
import argparse
import os
from pathlib import Path
import pty
import select
import shutil
import subprocess
import tempfile
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
HOST = HERE / "target/debug/rbel-log"
CARGO = ["cargo", "test", "--locked", "--config", "profile.dev.package.rbel-host.opt-level=3",
         "--bin", "rbel-log", "echo_timings", "--", "--ignored", "--nocapture"]
FIELDS = ("run,mode,turn,ask,transform,authorize,read,empty_echo,empty_mirror,"
          "scans,prepare,pack,json,bridge,db,return,startup,interactive")


def startup(folder, cli):
    command = ([ROOT / "coworkers/bin/rbel", "run", folder] if cli else
               [HOST, "--project", folder, folder / ".rbel.sqlite"])
    master, slave = pty.openpty()
    start = time.monotonic()
    with subprocess.Popen(command, stdin=slave, stdout=subprocess.PIPE,
                          cwd=ROOT, env=dict(os.environ, RBEL_LOG=str(folder / ".rbel.sqlite"))) as p:
        os.close(slave)

        def wait_for(marker):
            data = b""
            while marker not in data:
                if not select.select([p.stdout], [], [], 45)[0]:
                    raise TimeoutError(data[-200:])
                chunk = os.read(p.stdout.fileno(), 16384)
                if not chunk:
                    raise RuntimeError(data[-200:])
                data += chunk
        try:
            wait_for(b"example> ")
            ready = time.monotonic()
            os.write(master, b"""(ask 'echo "hello")\r""")
            wait_for(b'=> "HELLO"\n')
            done = time.monotonic()
            os.write(master, b"\x04")
            if p.wait(timeout=10):
                raise RuntimeError("REPL exit failed")
            return (ready-start)*1000, (done-ready)*1000
        finally:
            os.close(master)
            if p.poll() is None:
                p.terminate()


def run(mode, count):
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        for path in (HERE.parent / "echo").glob("*.rbel.md"):
            shutil.copy(path, folder)
        if mode in ("cli", "direct"):
            ready, ask = startup(folder, mode == "cli")
            return [mode + "," * 15 + f"{ready},{ask}"]
        env = dict(os.environ, ECHO_PROFILE_DIR=tmp, ECHO_PROFILE_MODE=mode,
                   ECHO_PROFILE_COUNT=str(count))
        proc = subprocess.run(CARGO, cwd=HERE, env=env, text=True, capture_output=True)
        rows = [line[4:] for line in proc.stdout.splitlines() if line.startswith("ROW ")]
        if proc.returncode or len(rows) != count:
            raise RuntimeError(proc.stderr[-900:] + proc.stdout[-900:])
        if mode != "timed":
            return [",".join(row.split(",")[:8]) + "," * 7 for row in rows]
        return rows


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument("--turns", type=int, default=20)
    parser.add_argument("--modes", nargs="+", default=["cli", "direct", "ram", "disk", "timed"],
                        choices=["cli", "direct", "ram", "disk", "timed"])
    args = parser.parse_args()
    if "cli" in args.modes or "direct" in args.modes:
        run("cli", 1)  # Build before measuring.
    print(FIELDS, flush=True)
    for i in range(args.runs):
        for mode in args.modes[i % len(args.modes):] + args.modes[:i % len(args.modes)]:
            for row in run(mode, args.turns):
                print(f"{i+1},{row}" + ("" if mode in ("cli", "direct") else ",,"), flush=True)
