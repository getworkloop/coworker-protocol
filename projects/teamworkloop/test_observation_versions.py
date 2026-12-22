"""Append fixture versions only to a new temporary log. No chat edit API needed."""
import json
import sqlite3
import subprocess
import tempfile
from pathlib import Path

from store_wire import command, replies, reply

app = Path(__file__).resolve().parent
binary = app.parent / "rbel-log/target/debug/rbel-log"


def run(*commands):
    result = subprocess.run([binary, "--project", app, db, "protocol-eng"],
                            input="".join(command(row)+"\n" for row in commands),
                            text=True, capture_output=True, timeout=300)
    assert result.returncode == 0, result.stderr
    ready, *rows = replies(result.stdout)
    assert ready == ["ready"] and len(rows) == len(commands)
    return rows


def symbol(s):
    return ["symbol", s]


def field(row, name):
    return next(f for f in row[4][1:] if f[1] == symbol(name))


def revise(kind, change):
    with sqlite3.connect(db) as log:
        entries = [json.loads(row[0]) for row in log.execute(
            "select entry from log where position>1 order by position")]
        commits = [item for entry in entries for item in
                   (entry[2:] if entry[1] == symbol("batch") else [entry])]
        row = next(r for c in reversed(commits) for r in (c[3] or [])[1:]
                   if r[1][2] == symbol(kind))
        stamp = ["integer", str(int(commits[-1][2][1])+1)]
        change(row)
        row[2] = stamp
        log.execute("insert into log(entry) values (?)", (json.dumps(
            ["list", symbol("commit"), stamp, ["list", row], None],
            separators=(",", ":")),))


with tempfile.TemporaryDirectory() as root:
    db = Path(root) / "fixture.sqlite"
    read = ["observations", "jose", "read", [2], 1]
    _, initial = run(["send", "randall", "post", "Original", 1, 1], read)
    save = ["observations", "jose", "id", [2, initial[2], 1, None], 1]
    receipt, = run(save)
    assert receipt[0] == "observed"
    with sqlite3.connect(db) as log:
        batch = json.loads(log.execute(
            "select entry from log order by position desc limit 1").fetchone()[0])
        assert batch[1] == symbol("batch")
        rows = [r for commit in batch[2:] for r in (commit[3] or [])[1:]]
        grade, = [r for r in rows if r[1][2] == symbol("grade")]
        invocation = rows[0]
        assert field(invocation, "action")[2] == symbol("observe--resource")
        assert field(invocation, "caller_ref")[2] == field(grade, "grader_ref")[2] == symbol("jose")
        assert all(set(str(x) for x in r[3][1:]) == {str(symbol("jose"))}
                   for r in rows if r != grade)
        assert field(rows[-1], "status_code")[2] == ["integer", "200"]
        assert field(grade, "rubric_ref")[2] is None
        assert grade[3][1:] == [symbol(name) for name in initial[4]]
    other = ["observations", "assistant", "id", [2, initial[2], 2, "Verified"], 1]
    second, after, retry, jobs = run(other, read, save, ["jobs"])
    assert second[2][1] == "assistant" and retry == receipt and jobs == []
    assert after[5] == [second[2], receipt[2]]
    revise("message", lambda r: field(r, "text").__setitem__(2, "Edited"))
    current, replay, stale, jobs = run(read, save, [*save[:2], "new", *save[3:]], ["jobs"])
    assert current[3][1] == "Edited" and current[5] == [] and jobs == []
    assert replay == receipt and stale == ["observation-error", "new", "stale"]
    revise("conversation", lambda r: r[4].append(
        ["list", symbol("jose-joined"), ["integer", "2"]]))
    for row in run(read, save):
        assert row[0] == "observation-error" and row[2] == "denied"
    # Randall still sees the conversation but loses access to the message.
    revise("message", lambda r: r[3].remove(symbol("randall")))
    for row in run([read[0], "randall", *read[2:]], [save[0], "randall", *save[2:]]):
        assert row[0] == "observation-error" and row[2] == "denied"
    print("Passed edited-message retry, stale write, empty jobs, audience, absent rubric, resource access and join cutoff")


# A Desktop observation read must still work after a long conversation.
# Keep the original message and grades while newer records accumulate.
with tempfile.TemporaryDirectory() as root:
    db = Path(root) / "history.sqlite"
    read = ["observations", "jose", "read", [2], 1]
    _, original = run(["send", "randall", "post", "Original", 1, 1], read)
    first = ["observations", "jose", "first", [2, original[2], 1, None], 1]
    last = ["observations", "assistant", "last", [2, original[2], 2, "Verified"], 1]
    posts = [["send", "randall", f"post-{i}", f"{i} " + "history " * 64, 1, i + 2]
             for i in range(100)]
    older, *_, newer = run(first, *posts, last)
    # Start the deadline after replay. A scan of every message body used
    # to block other Desktop requests until the host timed out.
    with subprocess.Popen([binary, "--project", app, db, "protocol-eng"],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as host:
        assert reply(host.stdout.readline().removesuffix("\n")) == ["ready"]
        try:
            output, _ = host.communicate((command(read) + "\n") * 3, timeout=30)
        except subprocess.TimeoutExpired:
            host.kill()
            raise
        assert host.returncode == 0
        assert [row[5] for row in replies(output)] == [[newer[2], older[2]]] * 3
    print("Passed observation order after 100 posts and restart")


# Reproduce a saved assistant edit from before personal integrations were
# installed. Strip only the new declaration entries in this disposable log.
with tempfile.TemporaryDirectory() as root:
    db = Path(root) / "upgrade.sqlite"
    edit = ["edit-coworker", "randall", "custom", "assistant", {"model": "example"}]
    assert run(edit)[0][0] == "coworker-edited"
    with sqlite3.connect(db) as log:
        pos, raw = log.execute(
            "select position, entry from log order by position desc limit 1").fetchone()
        entry = json.loads(raw)
        commit = entry[2] if entry[1] == symbol("batch") else entry
        definition = field(commit[3][1], "definition")[2]
        removed = set()
        for f in definition[1:]:
            if f[1] in [symbol(k) for k in ("actions", "integrations", "action_bindings")]:
                values = f[2][1:]
                kept = [v for v in values if v[1] not in (
                    symbol("observe--resource"), symbol("assistant/observe"))]
                assert len(kept) == len(values) - 1
                f[2] = ["list", *kept] if kept else None
                removed.add(f[1][1])
        assert len(removed) == 3
        log.execute("update log set entry=? where position=?",
                    (json.dumps(entry, separators=(",", ":")), pos))

    bad = ["edit-coworker", "randall", "flip", "assistant", {"default": "assistant/observe"}]
    copy = ["duplicate-coworker", "randall", "copy", "reviewer", "assistant"]
    bad_copy = [*bad[:2], "switch", "reviewer", {"default": "reviewer/assistant/observe"}]
    rejected, created, rejected_copy, _, jobs = run(
        bad, copy, bad_copy, ["ask", "randall", "post", "@assistant Hello", 1, 1], ["jobs"])
    assert rejected == ["conflict", "flip", "invalid-edit"], rejected
    assert created[0] == "coworker-created", created
    assert rejected_copy == ["conflict", "switch", "invalid-edit"], rejected_copy
    assert len(jobs) == 1
    source = jobs[0][-1]
    pending, delivery = run(["jobs"], ["undelivered", 0, source, "", 1])
    assert pending == jobs and delivery[-2] == "example"
    saved, = run(["observations", "assistant", "check", [source, delivery[-1], 1, None], 1])
    assert saved[0] == "observed"
    print("Passed saved edit upgrade, protected defaults, pending mention and observation after restart")
