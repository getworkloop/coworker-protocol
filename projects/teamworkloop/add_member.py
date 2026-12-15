"""Prepare a separate expanded room log while the assistant host is stopped."""
import fcntl
import json
import os
from pathlib import Path
import secrets
import sqlite3
import subprocess
import sys
from contextlib import closing

from chat import HOST, PROJECT, ROOMS


def history(db, role, requests):
    result = subprocess.run(
        [HOST, "--project", PROJECT, db, role],
        input="".join(json.dumps(request) + "\n" for request in requests),
        text=True, capture_output=True, check=True, timeout=120)
    ready, *rows = map(json.loads, result.stdout.splitlines())
    if ready != ["ready"] or len(rows) != len(requests):
        raise RuntimeError("Unexpected CWR response")
    return rows


def migrate(folder, name):
    previous, role = {"justin": ("assistant", "team"), "jose": ("team", "launch")}[name]
    revision, filename, people = ROOMS[previous]
    next_revision, destination, _ = ROOMS[role]
    old = folder / filename
    new = folder / (destination + ".staging")
    invite = folder / f"{name}.invite"
    if (folder / destination).exists() or new.exists() or invite.exists() or not old.is_file():
        raise RuntimeError(f"Expected an unmodified {revision} room")
    queries = [["next"]] + [["history", person] for person in people]
    before = history(old, previous, queries)
    if before[0]:
        raise RuntimeError("Wait for the pending response before changing membership")

    def sym(name):
        return ["symbol", name]

    def integer(n):
        return ["integer", str(n)]

    with closing(sqlite3.connect(old)) as source, closing(sqlite3.connect(new)) as db:
        source.backup(db)
        header = ["list", sym("cwr-log-v1"), sym("launch"), revision]
        if json.loads(db.execute("SELECT entry FROM log WHERE position=1").fetchone()[0]) != header:
            raise RuntimeError("Unexpected log revision")
        # Preserve every historical resource version and reader list. Only
        # the new conversation version and subsequent posts admit the new member.
        thread = ["list", sym("launch"), sym("conversation"), integer(1)]
        current = None
        for entry, in db.execute("SELECT entry FROM log WHERE position>1 ORDER BY position"):
            record = json.loads(entry)
            for change in record[2:] if record[1] == sym("batch") else [record]:
                _, tag, version, rows, _ = change
                if tag != sym("commit"):
                    raise RuntimeError("Unexpected log entry")
                for row in (rows or [])[1:]:
                    if row[1] == thread:
                        current = row
        if not current or current[3] != ["list", *map(sym, people), sym("assistant")]:
            raise RuntimeError("Unexpected conversation membership")
        checkpoint = integer(int(version[1]) + 1)
        current[2] = checkpoint
        current[3].insert(-1, sym(name))
        participants = next(field for field in current[4][1:] if field[1] == sym("participants"))
        participants[2] = current[3]
        current[4].append(["list", sym(f"{name}-joined"), checkpoint])
        change = ["list", sym("commit"), checkpoint, ["list", current], None]
        header[-1] = next_revision
        with db:
            db.execute("UPDATE log SET entry=? WHERE position=1", (json.dumps(header),))
            db.execute("INSERT INTO log(entry) VALUES (?)", (json.dumps(change),))
    if history(new, role, queries + [["history", name]]) != before + [[]]:
        raise RuntimeError("History mismatch")
    with invite.open("x") as out:
        json.dump(dict(cert=(folder / "host.pem").read_text(), token=secrets.token_hex(32)), out)
    new.rename(folder / destination)
    print("Verified original histories and empty initial history for the new member")


if __name__ == "__main__":
    os.umask(0o077)
    room = Path(sys.argv[1]).resolve()
    with (room / "host.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        migrate(room, sys.argv[2])
