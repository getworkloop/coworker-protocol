"""Interrupt a real Echo host after admission and compare its ordered log on recovery."""
import argparse
from contextlib import closing, contextmanager
import hashlib
import json
from pathlib import Path
import select
import sqlite3
import subprocess
import time

PROJECT = Path(__file__).resolve().parent
STATE = "(let (checkpoint rows receipts . indexes) (cwr/get--graph-state runner/graph) (list checkpoint (length receipts)))"
POLL = "(cwr/next--response (second (first runner/workers)) '(echo))"
HISTORY = '((console "alpha") (console "abc") (console "beta") (echo "ALPHA") (echo "BETA") (mirror "cba"))'

# Read the same synthetic graph through one session before and after every edit.
# The older row becomes eligible while the second pending request remains live.
ACCESS = """
(with (a (list 'echo-graph 'response 1) b (list 'echo-graph 'response 2)
       row (function (ref version state)
             (list ref version '(echo)
               (record/create 'state state 'action 'respond_to--message
                 'executor_ref 'echo 'execution_integration_ref 'echo)))
       older (row a 1 'completed) later (row b 2 'pending)
       cell (list (list 2 (list later older) nil))
       session (cwr/open--session (list (first runner/graph) cell) 'echo 'echo)
       grants (list 'echo) grant-alias grants
       state-alias (rest (first (first (drop older 3))))
       readers-alias (drop older 2)
       poll (function () (try msg
              (let result (cwr/next--response session grants)
                (if (identical? result a) 'first
                    (if (identical? result b) 'second 'empty))) msg msg)))
  (list (poll) (do (bel/xar state-alias 'pending) (poll))
        (do (bel/xar readers-alias '(mirror)) (poll))
        (do (bel/xar readers-alias '(echo)) (poll))
        (do (bel/xar grant-alias 'missing) (poll))
        (do (bel/xar grant-alias 'echo) (poll))
        (do (bel/xar state-alias 'completed) (poll))))
"""


def equal(actual, expected, where):
    if actual != expected:
        raise AssertionError(f"{where}: expected {expected!r}, observed {actual!r}")


@contextmanager
def host(exe, out, phase):
    with (out / f"{phase}.stderr").open("wb") as log, subprocess.Popen(
        [exe, "--project", PROJECT, out / "echo.sqlite"], stdin=subprocess.PIPE,
        stdout=subprocess.PIPE, stderr=log, bufsize=0,
    ) as proc:
        try:
            yield proc
            if proc.poll() is None:
                proc.stdin.close()
                equal(proc.wait(timeout=30), 0, phase)
            equal(proc.stdout.read(), b"", phase)
        finally:
            if proc.poll() is None:
                proc.kill()
                proc.wait()


def ask(proc, form, answer, *, timeout=120):
    # The project's stdin reader accepts one source form per line.
    proc.stdin.write((" ".join(line.strip() for line in form.splitlines()) + "\n").encode())
    # A partial reply makes the pipe readable before a full line is available.
    deadline = time.monotonic() + timeout
    reply = bytearray()
    while b"\n" not in reply:
        remaining = deadline - time.monotonic()
        if remaining <= 0 or not select.select([proc.stdout], [], [], remaining)[0]:
            raise TimeoutError(form)
        chunk = proc.stdout.read(4096)  # host() opens an unbuffered pipe.
        if not chunk:
            raise EOFError(form)
        reply.extend(chunk)
    equal(reply.decode(), f"=> {answer}\n", form)


def read_log(out):
    db = (out / "echo.sqlite").as_uri() + "?mode=ro"
    with closing(sqlite3.connect(db, uri=True)) as conn:
        equal(conn.execute("PRAGMA integrity_check").fetchall(), [("ok",)], "integrity")
        rows = conn.execute("SELECT position, entry FROM log ORDER BY position").fetchall()
    equal([pos for pos, _ in rows], list(range(1, len(rows) + 1)), "physical positions")
    return [entry for _, entry in rows]


def commit_receipts(entries):
    checkpoints = []
    for pos, entry in enumerate(entries, 1):
        tagged = json.loads(entry)
        equal(tagged[0], "list", f"position {pos}")
        tag = tagged[1]
        if pos == 1:
            equal(tagged[1:], [["symbol", "cwr-log-v1"], ["symbol", "echo-graph"], "echo-v2"], "header")
            continue
        if tag == ["symbol", "batch"]:
            equal(len(tagged), 4, f"batch at {pos}")
            commits = tagged[2:]
        else:
            commits = [tagged]
        for commit in commits:
            kind, number, rows, receipts = commit[1:]
            equal(kind, ["symbol", "commit"], f"position {pos}")
            equal(number, ["integer", str(len(checkpoints) + 1)], f"checkpoint at {pos}")
            for row in rows[1:]:
                equal(row[2], number, f"row version at {pos}")
            keys = [receipt[1] for receipt in receipts[1:]] if receipts else []
            checkpoints.append((pos, keys))
    return checkpoints


def expected_receipts():
    def key(*parts):
        return [["list", *[["symbol", part] for part in parts[:-1]], parts[-1]]]

    expected = [(2, [])]
    for pos, request in [(3, 1), (4, 3), (5, 5), (9, 10)]:
        send = f"cwr-say-{request}"
        expected += [(pos, key("console", send)), (pos, key("respond_to--message", "console", send))]
    for pos, worker, ref in [(6, "echo", 3), (7, "echo", 7), (8, "mirror", 5), (10, "echo", 12)]:
        expected.append((pos, key("reply_to--message", worker, f"reply-{ref}")))
    return sorted(expected, key=lambda item: item[0])


def run(exe, out, reference):
    out.mkdir(parents=True, exist_ok=False)
    with host(exe, out, "admit") as proc:
        ask(proc, "(coworkers)", "(echo mirror)")
        ask(proc, ACCESS, "(second first resource-unavailable first permission-denied first second)")
        for worker, message, version in [("echo", "alpha", 3), ("mirror", "abc", 5), ("echo", "beta", 7)]:
            ask(proc, f"""(submit '{worker} "{message}")""", f"(echo-graph response {version})")
        ask(proc, POLL, "(echo-graph response 3)")
        ask(proc, """(with (worker (second (first runner/workers)) grants (list 'echo)
                            alias grants poll (function () (cwr/next--response worker grants)))
                       (list (poll) (do (bel/xar alias 'missing) (try msg (poll) msg 'unexpected))
                             (do (bel/xar alias 'echo) (poll))))""",
            "(#1=(echo-graph response 3) permission-denied #1)")
        ask(proc, STATE, "(7 6)")
        before = read_log(out)
        equal(len(before), 5, "admissions")
        proc.kill()
        equal(proc.wait(timeout=10), -9, "interrupt")
    with host(exe, out, "drain") as proc:
        ask(proc, "(history)", HISTORY)
        ask(proc, STATE, "(10 9)")
        ask(proc, POLL, "nil")
        drained = read_log(out)
        equal(drained[:5], before, "prefix after restart")
        equal(len(drained), 8, "three completions")
    with host(exe, out, "reopen") as proc:
        ask(proc, "(history)", HISTORY)
        ask(proc, "(resume-work)", "nil")
        equal(read_log(out), drained, "repeated drain")
        ask(proc, """(ask 'echo "alpha")""", '"ALPHA"')
        ask(proc, STATE, "(13 12)")
        ask(proc, "(history)", HISTORY[:-1] + ' (console "alpha") (echo "ALPHA"))')
    final = read_log(out)
    equal(final[:8], drained, "prefix after new request")
    equal(len(final), 10, "final physical position")
    equal(commit_receipts(final), expected_receipts(), "ordered commit and receipt keys")

    digests = [hashlib.sha256(row.encode()).hexdigest() for row in final]
    (out / "positions.json").write_text(json.dumps(digests, indent=2) + "\n")
    if reference:
        expected = json.loads(reference.read_text())
        equal(len(digests), len(expected), "reference positions")
        for pos, (actual, wanted) in enumerate(zip(digests, expected), 1):
            equal(actual, wanted, f"log entry at position {pos}")
    print("Verified interrupted admissions, two reopens, 10 positions, 13 checkpoints and 12 receipts.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("host", type=Path)
    parser.add_argument("output", type=Path, help="fresh evidence directory")
    parser.add_argument("--reference", type=Path, help="compare every entry with a base positions.json")
    args = parser.parse_args()
    run(args.host.resolve(), args.output.resolve(), args.reference)
