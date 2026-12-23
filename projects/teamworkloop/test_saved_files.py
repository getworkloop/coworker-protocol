"""Replay attachments from a disposable graph with pre-#534 file lists."""
import json
import sqlite3
import subprocess
import tempfile
from pathlib import Path

from store_wire import command, replies

app = Path(__file__).resolve().parent
host = app.parent / "rbel-log/target/debug/rbel-log"


def run(db, *requests):
    result = subprocess.run(
        [host, "--project", app, db, "assistant"],
        input="".join(command(row) + "\n" for row in requests),
        text=True, capture_output=True, timeout=120, check=True,
    )
    ready, *rows = replies(result.stdout)
    assert ready == ["ready"]
    return rows


def manifest(files, *markers):
    rows = [["list", *markers, *file] for file in files]
    field = ["list", ["symbol", "files"], ["list", *markers, *rows]]
    return json.dumps(field, separators=(",", ":"))


with tempfile.TemporaryDirectory() as folder:
    db = Path(folder) / "room.sqlite"
    files = [["a.png", "image/png", "4", "hash"], ["b.txt", "text/plain", "7", "other"]]
    post = ["send", "randall", "key", "photo", 1, 123, files]
    sent, = run(db, post)
    ref = sent[0][1][3]

    # Only change how the fixture stores its files. Keep the real receipt.
    with sqlite3.connect(db) as log:
        pos, text = log.execute("SELECT position, entry FROM log ORDER BY position DESC LIMIT 1").fetchone()
        assert text.count(manifest(files)) == 1
        old = text.replace(manifest(files), manifest(files, ["symbol", "array"]))
        log.execute("UPDATE log SET entry=? WHERE position=?", (old, pos))

    history, lookup, retry, changed = run(
        db, ["history", {"member": "dan", "conversation": 1}],
        ["files", "dan", ref[2], "", 1], post, [*post[:-1], files[:1]],
    )
    assert history[0][6] == lookup == files
    assert retry == ["replay", ref]
    assert changed == ["conflict"]
    with sqlite3.connect(db) as log:
        assert log.execute("SELECT position, entry FROM log WHERE position>=?", (pos,)).fetchall() == [(pos, old)]
    print("Passed saved attachment history, lookup, retry and conflict checks")
