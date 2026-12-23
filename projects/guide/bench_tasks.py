"""Time two Guide requests and re-append the second request's four records."""
import argparse
from contextlib import closing
import os
from pathlib import Path
import sqlite3
import statistics
import subprocess
import tempfile
import time

GUIDE = Path(__file__).resolve().parent
HOST = GUIDE.parent / "rbel-log/target/debug/rbel-log"


def measure(host, root, helper):
    db = root / "log.sqlite"
    start = time.monotonic()
    with subprocess.Popen(
        [host, "--project", GUIDE, db], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
        text=True, env=dict(os.environ, RBEL_MODEL=str(helper)),
    ) as proc:
        def query(form, expected):
            print(form, file=proc.stdin, flush=True)
            result = proc.stdout.readline().rstrip()
            if result != "=> " + expected:
                raise ValueError((form, result, expected))

        def ask():
            query('(ask \'guide "Please create a task to buy milk")', '"Created task: buy milk"')

        ask()
        first = time.monotonic()
        ask()
        second = time.monotonic()
        query("(tasks)", '("buy milk" "buy milk")')

        # Two setup records and four per request. Decode outside the timed region.
        query('(do (set changes (map (list 6 7 8 9) '
              '(function (pos) (second (log/read "log" pos))))) (length changes))', "4")
        ready = time.monotonic()
        query('(bel/map (function (pos change) (log/append "log" pos change)) '
              '(list 10 11 12 13) changes)', "(11 12 13 14)")
        written = time.monotonic()

    with closing(sqlite3.connect(db)) as conn:
        rows = [row[0] for row in conn.execute("SELECT entry FROM log ORDER BY position")]
    if proc.returncode or len(rows) != 14 or rows[6:10] != rows[10:]:
        raise ValueError("Re-encoding changed the log")
    return (first - start, second - first, written - ready), rows[:10]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("hosts", nargs="*", type=Path, default=[HOST])
    parser.add_argument("--runs", type=int, default=5)
    args = parser.parse_args()
    if args.runs < 1:
        parser.error("--runs must be positive")
    results = {host.resolve(): [] for host in args.hosts}
    reference = None
    print("run host first_ms second_ms four_appends_ms")
    with tempfile.TemporaryDirectory() as folder:
        helper = Path(folder) / "model"
        helper.write_text("""#!/bin/sh
read -r request
printf '%s' '["task","buy milk"]'
""")
        helper.chmod(0o700)
        for i in range(args.runs):
            order = list(results)
            if i % 2:
                order.reverse()
            for host in order:
                with tempfile.TemporaryDirectory() as root:
                    times, rows = measure(host, Path(root), helper)
                if reference is None:
                    reference = rows
                if rows != reference:
                    raise ValueError(f"{host} produced different log entries")
                results[host].append(times)
                print(i + 1, host, *(round(t * 1000, 1) for t in times), flush=True)
    for host, runs in results.items():
        print("median", host, *(round(statistics.median(col) * 1000, 1) for col in zip(*runs)))


if __name__ == "__main__":
    main()
