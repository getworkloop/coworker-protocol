"""Local, single-user experiment archive. One invocation per transaction."""
import json
import os
import re
import secrets
import sqlite3
import sys
from pathlib import Path

from projects.teamworkloop.store_wire import data, read_call


# New entries are quoted RBel data. Older archives stored JSON arrays
# with "s" for a symbol and "l" for a list. Translate on read only.
def legacy_datum(value):
    if isinstance(value, str):
        return '"' + value.replace('\\', '\\\\').replace('"', '\\"') + '"'
    if type(value) is int:
        return str(value)
    if isinstance(value, list):
        if not value:
            return "()"
        if value[0] == "l":
            return "(" + " ".join(map(legacy_datum, value[1:])) + ")"
        if value[0] == "s" and len(value) == 2 and isinstance(value[1], str):
            name = value[1]
            if name != "nil" and re.fullmatch(r"[A-Za-z][A-Za-z0-9_/-]*", name):
                return name
            return "¦" + name.replace('\\', '\\\\').replace('¦', '\\¦') + "¦"
    raise ValueError("invalid archived value")


def datum(text):
    if text.startswith("'"):
        return text[1:]
    return legacy_datum(json.loads(text))


def operate(db, command, args):
    if command == "create":
        db.execute("create table experiment (definition text, started integer)")
        db.execute("create table cases (id integer primary key, token text unique, "
                   "evidence text, metadata text, position integer unique, answer text)")
        db.execute("create table reviews (case_id integer, assessment text)")
        db.execute("insert into experiment values (?, 0)", (args[0],))
        return "created"
    definition, started = db.execute("select * from experiment").fetchone()
    if command == "add" and not started:
        evidence, metadata, assessment = args
        key = db.execute("insert into cases(token,evidence,metadata) values (?,?,?)",
                         (secrets.token_hex(12), evidence, metadata)).lastrowid
        db.execute("insert into reviews values (?,?)", (key, assessment))
        return str(key)
    if command == "start" and not started:
        ids = [row[0] for row in db.execute("select min(id) from cases group by datum(evidence)")]
        if not ids:
            raise ValueError("empty batch")
        secrets.SystemRandom().shuffle(ids)
        db.executemany("update cases set position=? where id=?", enumerate(ids))
        db.execute("update experiment set started=1")
        started = True
    current = db.execute("select token,evidence from cases where position is not null and answer is null "
                         "order by position limit 1").fetchone()
    if command in ("next", "start") and started:
        return [current[0], datum(current[1])] if current else []
    if command == "answer" and started and current and args[0] == current[0]:
        db.execute("update cases set answer=? where datum(evidence)=?",
                   (args[1], datum(current[1])))
        return "saved"
    if started and current:
        raise ValueError("blind review in progress")
    if command == "regrade":
        key, assessment = args
        if not db.execute("select 1 from cases where id=?", (key,)).fetchone():
            raise ValueError("unknown case")
        db.execute("insert into reviews values (?,?)", (key, assessment))
        return "saved"
    if command == "archive":
        return [datum(definition), [[str(key), datum(evidence), datum(metadata),
                datum(answer) if answer else "",
                [datum(row[0]) for row in db.execute(
                    "select assessment from reviews where case_id=? order by rowid", (key,))]]
                for key, evidence, metadata, answer in db.execute(
                    "select id,evidence,metadata,answer from cases order by id")]]
    raise ValueError("unexpected review operation")


def main():
    command, name, *args = read_call(sys.stdin.readline())
    signature = {
        "create": (str,), "add": (str, str, str), "start": (), "next": (),
        "answer": (str, str), "archive": (), "regrade": (int, str),
    }
    if not isinstance(name, str) or signature.get(command) != tuple(map(type, args)):
        raise ValueError("invalid review request")
    path = Path(name).absolute()
    if command == "create":
        os.close(os.open(path, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600))
    with sqlite3.connect(path.as_uri() + "?mode=rw", uri=True) as db:
        db.create_function("datum", 1, datum, deterministic=True)
        db.execute("begin immediate")
        result = operate(db, command, args)
    print(data(result))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, sqlite3.Error) as error:
        print(data(["error", str(error)]))
