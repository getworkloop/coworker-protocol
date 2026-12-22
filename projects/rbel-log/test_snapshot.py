"""End-to-end disposable launch-v4 recovery. No network, provider or real room."""

import json
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess
import tempfile
import sys
import time

here = Path(__file__).resolve().parent
exe = here / "target/debug/rbel-log"
app = here.parent / "teamworkloop"
sys.path.insert(0, str(app))
from store_wire import command, replies

people = ("randall", "dan", "justin", "jose")


def run(db, commands, mode="", project=app, role="launch", cache_dir=None):
    env = {"HOME": str(db.parent)}
    if mode:
        env["RBEL_GRAPH_CACHE"] = str(cache_dir or db.parent)
    if mode in ("saved", "disabled"):
        env["RBEL_BUILD_CACHE"] = "1"
    start = time.monotonic()
    result = subprocess.run(
        [exe, "--project", project, db, role],
        env=env,
        input="".join(command(c) + "\n" for c in commands),
        capture_output=True,
        text=True,
        timeout=90,
    )
    assert not result.returncode, result.stderr[-300:]
    rows = list(replies(result.stdout))
    assert rows[0] == ["ready"] and len(rows) == len(commands) + 1
    if mode == "disabled":
        assert "snapshot " not in result.stderr, result.stderr
    elif mode:
        assert "snapshot " + mode in result.stderr, result.stderr
    return rows[1:], round(time.monotonic() - start, 3)


def entries(db):
    with sqlite3.connect(db) as c:
        assert c.execute("pragma integrity_check").fetchone() == ("ok",)
        return c.execute("select position,entry from log order by position").fetchall()


def check_cache_collision(folder):
    db = folder / "state"
    (folder / "key").write_bytes(os.urandom(32))
    expected = run(db, [["catalog"]])[0]
    rows = entries(db)
    assert rows
    original = db.read_bytes()
    alias = folder / "alias"
    alias.symlink_to(folder, target_is_directory=True)
    for cache in (folder, alias):
        assert run(db, [["catalog"]], "disabled", cache_dir=cache)[0] == expected
        assert db.read_bytes() == original
        assert entries(db) == rows
    print("Cache publication preserved the log at state and through a directory alias")


def check(folder):
    # Upgrade a three-reader log so one identity really has less history.
    (folder / "host.pem").write_text("unused")
    run(
        folder / "launch-v3.sqlite",
        [["send", "dan", "early", "before membership", 1, 1]],
        role="team",
    )
    subprocess.run(
        [
            "deno",
            "run",
            "--cached-only",
            "-A",
            app / "io.ts",
            "add_member",
            folder,
            "jose",
        ],
        check=True,
        timeout=90,
    )
    db = folder / "launch-v4.sqlite"
    key = folder / "key"
    key.write_bytes(os.urandom(32))
    state = folder / "state"

    # Produce completed, stopped and pending work with the actual launch API.
    def ask(k):
        return ["ask", "randall", k, "hello " + k, 1, 0]

    jobs = run(db, [["catalog"], ask("a"), ["jobs"]])[0][-1]
    jobs = run(db, [["reply", jobs[0][0], "answer", 0], ask("b"), ["jobs"]])[0][-1]
    stop = ["stop", {"member": "randall", "message": jobs[0][-1], "receipt": "stop-b", "conversation": 1}]
    send = ["send", "randall", "c", "saved", 1, 0]
    assert run(db, [stop, ask("pending"), send])[0][0] == ["stopped"]
    old = entries(db)
    assert run(db, [], "saved")[0] == []
    original = state.read_bytes()
    assert int.from_bytes(original[:8], "little") == len(old)
    # A receipt at the SAME checkpoint as the snapshot must be replayed.
    e = json.loads(old[-1][1])
    if e[1] == ["symbol", "batch"]:
        requests = next(x[4] for x in e[2:] if x[4])
        e = e[-1]
        e[4] = requests
    receipt = e[4]
    assert receipt[1][1][-1] == "c", str(receipt)[:160]
    receipt[1][1][-1] = "retry-alias"
    e[3] = None
    with sqlite3.connect(db) as c:
        c.execute("insert into log(entry) values(?)", (json.dumps(e),))
    before = entries(db)
    read = [["catalog"], ["jobs"], ["stops", "randall"], ["pending", "randall"]]
    for person in people:
        read.extend([["history", {"member": person, "conversation": 1}], ["positions", person]])
    expected = run(db, read)[0]
    assert expected[4][0][1] == "before membership"
    assert expected[10] == expected[4][1:]
    assert len(expected[1]) == len(expected[2]) == len(expected[3]) == 1
    assert run(db, read, "verified")[0] == expected
    denied = ["stop", {"member": "dan", "message": expected[1][0][-1], "receipt": "not-owner", "conversation": 1}]
    assert run(db, [denied], "verified")[0] == [["denied"]]
    retry = ["send", "randall", "retry-alias", "saved", 1, 0]
    assert [x[0] for x in run(db, [retry, stop, send], "verified")[0]] == ["replay"] * 3
    assert entries(db) == before
    print(
        "pending, stopped, completed, same-checkpoint receipt, retries and four readers passed",
        flush=True,
    )
    # Both paths commit the same new write and recover once more.
    full = folder / "full.sqlite"
    shutil.copyfile(db, full)
    write = ["send", "dan", "d", "next", 1, 1797552000123]
    assert run(db, [write], "verified")[0] == run(full, [write])[0]
    assert entries(full) == entries(db) and entries(db)[: len(before)] == before
    expected = run(full, read)[0]
    assert run(db, read, "verified")[0] == expected
    assert entries(db) == entries(full)
    print("new write and second restart passed", flush=True)
    # Interrupted publication leaves the old authenticated file intact.
    (folder / "state.0.tmp").write_bytes(original[:32])
    assert run(db, read, "verified")[0] == expected
    for name, bad in [
        ("missing", None),
        ("truncated", original[:24]),
        ("bit flip", original[:-1] + bytes([original[-1] ^ 1])),
    ]:
        if bad is None:
            state.unlink()
        else:
            state.write_bytes(bad)
        assert run(db, read, "miss")[0] == expected, name
    state.write_bytes(original)
    trusted_key = key.read_bytes()
    key.write_bytes(os.urandom(32))
    assert run(db, read, "miss")[0] == expected
    key.write_bytes(trusted_key)
    # A log shorter than the checkpointed prefix still opens via full replay.
    short = folder / "short.sqlite"
    shutil.copyfile(db, short)
    with sqlite3.connect(short) as c:
        c.execute("delete from log where position>=?", (len(old),))
    assert run(short, read, "miss")[0] == run(short, read)[0]
    # Invalid commits after the verified position must still fail.
    broken = folder / "broken.sqlite"
    shutil.copyfile(db, broken)
    with sqlite3.connect(broken) as c:
        c.execute(
            "insert into log(entry) values(?)",
            (json.dumps(["list", ["symbol", "batch"]]),),
        )
    bad_rows = entries(broken)
    for mode in ({}, {"RBEL_GRAPH_CACHE": str(folder)}):
        rejected = subprocess.run(
            [exe, "--project", app, broken, "launch"],
            env=mode,
            input=b"",
            capture_output=True,
            timeout=90,
        )
        assert rejected.returncode and b"empty-graph-batch" in rejected.stderr
    assert entries(broken) == bad_rows
    other = folder / "other"
    shutil.copytree(app, other)
    p = other / "cwr.rbel.md"
    p.write_text(p.read_text().replace('"launch-v4"', '"launch-v5"'))
    fork = folder / "fork.sqlite"
    shutil.copyfile(db, fork)
    with sqlite3.connect(fork) as c:
        c.execute(
            "update log set entry=replace(entry,'launch-v4','launch-v5') where position=1"
        )
    assert run(fork, read, "miss", other)[0] == expected
    shutil.copyfile(db, fork)
    with sqlite3.connect(fork) as c:
        c.execute(
            "update log set entry=replace(entry,'hello a','hello z') where position<=?",
            (len(old),),
        )
    changed = run(fork, read)[0]
    assert changed != expected and run(fork, read, "miss")[0] == changed
    assert state.read_bytes() == original and entries(db) == entries(full)
    print(
        "interrupted, missing, truncated, corrupt, different revision and divergent prefix passed"
    )


def check_history_access(folder):
    # Keep the reply in history, but remove the source from the thread.
    # Only the per-resource check on the quote can now protect its text.
    db = folder / "restricted.sqlite"
    ask = ["ask", "randall", "q", "restricted source", 1, 0]
    jobs = run(db, [["catalog"], ask, ["jobs"]])[0][-1]
    run(db, [["reply", jobs[0][0], "answer", 0]])
    history = ["history", {"member": "dan", "conversation": 1}]
    source, reply = run(db, [history])[0][0]
    assert reply[2] == source[1] and reply[4] == source[3]
    key = ["list", ["symbol", "launch"], ["symbol", "message"],
           ["integer", str(source[3][2])]]
    with sqlite3.connect(db) as c:
        for pos, raw in entries(db):
            entry = json.loads(raw)
            commits = entry[2:] if entry[1] == ["symbol", "batch"] else [entry]
            for commit in commits:
                if commit[1] != ["symbol", "commit"]:
                    continue
                for row in commit[3][1:]:
                    if row[1] == key:
                        row[3].remove(["symbol", "dan"])
                    if ["symbol", "conversation"] in row[1]:
                        for field in row[4][1:]:
                            if field[1] == ["symbol", "message_refs"] and field[2] and key in field[2]:
                                field[2].remove(key)
            c.execute("update log set entry=? where position=?", (json.dumps(entry), pos))
    allowed = ["history", {"member": "randall", "conversation": 1}]
    assert run(db, [allowed])[0] == [[reply]]
    (folder / "key").write_bytes(os.urandom(32))
    run(db, [], "saved")
    for cached in (False, True):
        env = {"HOME": str(folder)}
        if cached:
            env["RBEL_GRAPH_CACHE"] = str(folder)
        result = subprocess.run(
            [exe, "--project", app, db, "launch"], env=env,
            input=command(history) + "\n", capture_output=True, text=True, timeout=90,
        )
        assert result.returncode and "resource-unavailable" in result.stderr
        assert result.stdout.splitlines() == ['(ready)']
        if cached:
            assert "snapshot verified" in result.stderr
    print("Denied unreadable quote with and without snapshot")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as d:
        check_cache_collision(Path(d))
    with tempfile.TemporaryDirectory() as d:
        check(Path(d))
    with tempfile.TemporaryDirectory() as d:
        check_history_access(Path(d))
