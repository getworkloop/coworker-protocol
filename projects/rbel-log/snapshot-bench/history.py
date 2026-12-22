"""Separate catalog and history calls on a copy, without Desktop, TLS or a provider."""

from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, str(Path("app").resolve()))
from store_wire import command, reply

n = int(sys.argv[1])
with tempfile.TemporaryDirectory() as d:
    db = Path(d) / "copy.sqlite"
    source = Path(f"workloads/{n}.sqlite").resolve()
    with (
        sqlite3.connect(source.as_uri() + "?mode=ro", uri=True) as src,
        sqlite3.connect(db) as copy,
    ):
        src.backup(copy)
        rows = copy.execute("select * from log order by position").fetchall()
    env = dict(HOME=d, RBEL_GRAPH_CACHE=str(Path(f"cache-{n}").resolve()))
    with subprocess.Popen(
        [
            "sandbox-exec",
            "-p",
            "(version 1)(allow default)(deny network*)",
            str(Path("binary").resolve()),
            "--project",
            "app",
            db,
            "launch",
        ],
        env=env,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    ) as p:
        try:

            def query(*args):
                p.stdin.write(command(args).encode() + b"\n")
                p.stdin.flush()
                return reply(p.stdout.readline().decode())

            assert reply(p.stdout.readline().decode()) == ["ready"]
            start = time.monotonic()
            # "catalog" creates default channels on a fresh graph.
            catalog = query("catalog-read")
            split = time.monotonic()
            messages = sum(
                len(query("history", {"member": "randall", "conversation": r[0]})) for r in catalog
            )
            end = time.monotonic()
            print(
                n,
                len(catalog),
                messages,
                "catalog",
                round(split - start, 3),
                "history",
                round(end - split, 3),
            )
        finally:
            p.terminate()
            p.wait(timeout=20)
            assert b"snapshot verified" in p.stderr.read()
    with sqlite3.connect(db) as copy:
        assert copy.execute("pragma integrity_check").fetchone() == ("ok",)
        assert rows == copy.execute("select * from log order by position").fetchall()
