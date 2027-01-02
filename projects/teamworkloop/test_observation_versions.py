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


def revise(kind, change, number=None):
    with sqlite3.connect(db) as log:
        entries = [json.loads(row[0]) for row in log.execute(
            "select entry from log where position>1 order by position")]
        commits = [item for entry in entries for item in
                   (entry[2:] if entry[1] == symbol("batch") else [entry])]
        row = next(r for c in reversed(commits) for r in (c[3] or [])[1:]
                   if r[1][2] == symbol(kind) and
                   (number is None or int(r[1][3][1]) == number))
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
    react = ["reactions", "jose", "ack", [2, "add", "👍"], 1]
    reactions = ["reactions", "jose", "read", [2], 1]
    history = ["reaction-history", "jose"]
    added, rooms, snapshot, replay, jobs = run(react, history, reactions, react, ["jobs"])
    assert rooms[0] == [["reaction-state", 1, 2, [["jose", "👍"]]]]
    assert added == replay and added[0] == "reacted" and jobs == []
    assert snapshot == ["reactions", "read", [["jose", "👍"]]]
    revise("message", lambda r: field(r, "text").__setitem__(2, "Edited"))
    current, replay, stale, jobs = run(read, save, [*save[:2], "new", *save[3:]], ["jobs"])
    assert current[3][1] == "Edited" and current[5] == [] and jobs == []
    assert replay == receipt and stale == ["observation-error", "new", "stale"]
    revise("conversation", lambda r: r[4].append(
        ["list", symbol("jose-joined"), ["integer", "2"]]))
    for row in run(read, save):
        assert row[0] == "observation-error" and row[2] == "denied"
    for row in run(reactions, react, [*react[:2], "new", *react[3:]]):
        assert row[0] == "reaction-error" and row[2] == "denied"
    hidden, visible = run(history, ["reaction-history", "randall"])
    assert not any(hidden) and visible == rooms
    joined, original = run(*(
        ["history-pages", dict(member=name, conversations=[1], offset=0, limit=8)]
        for name in ("jose", "randall")))
    assert joined == [[1, 0]]
    assert original[0][:2] == [1, 0] and original[0][2][1] == "Edited"
    # Randall still sees the conversation but loses access to the message.
    revise("message", lambda r: r[3].remove(symbol("randall")))
    for row in run([read[0], "randall", *read[2:]], [save[0], "randall", *save[2:]]):
        assert row[0] == "observation-error" and row[2] == "denied"
    for row in run([reactions[0], "randall", *reactions[2:]], [react[0], "randall", *react[2:]]):
        assert row[0] == "reaction-error" and row[2] == "denied"
    hidden, = run(["reaction-history", "randall"])
    assert not any(hidden)
    print("Passed edited-message retry, stale write, empty jobs, audience, absent rubric, resource access and join cutoff")


# A shared directory can still contain an unreadable conversation. Even
# without an origin message, omit it from every Desktop startup snapshot.
with tempfile.TemporaryDirectory() as root:
    db = Path(root) / "restricted.sqlite"
    run(["catalog"])
    branch, = run(["create", "randall", "branch", "Restricted", 1, 0])
    run(["ask", "randall", "request", "@assistant check", branch[0], 1])
    revise("conversation", lambda row: row[3].remove(symbol("jose")))
    # Alternate members on a single writer, then change the directory.
    # A cached catalog must neither cross audiences nor outlive the edit.
    visible = ["desktop-catalog", "randall"]
    restricted = ["desktop-catalog", "jose"]
    before, hidden, repeat, _, after, hidden_after = run(
        visible, restricted, visible, ["rename", "randall", "edit", "Updated", branch[0]],
        visible, restricted)
    assert before == repeat and hidden == hidden_after
    assert not any(row[0] == branch[0] for row in hidden[1])
    assert next(row[1] for row in before[1] if row[0] == branch[0]) == "Restricted"
    assert next(row[1] for row in after[1] if row[0] == branch[0]) == "Updated"
    for member in ("jose", "randall"):
        history, live, positions, reactions, pending = run(
            ["catalog-read", member], ["desktop-catalog", member],
            ["positions", member], ["reaction-history", member], ["pending", member])
        ids = [row[0] for row in history]
        assert 1 in ids and (branch[0] in ids) == (member == "randall")
        assert ids == [row[0] for row in live[1]] == [row[0] for row in positions]
        assert len(reactions) == len(ids)
        assert [row[0] for row in pending] == ([branch[0]] if member == "randall" else [])
    print("Passed restricted branch and shared Desktop startup snapshots")


# A readable branch does not grant access to either post or its parent.
with tempfile.TemporaryDirectory() as root:
    db = Path(root) / "origins.sqlite"
    _, _, branch = run(["catalog"], ["send", "randall", "origin", "Original", 1, 1],
                       ["create", "randall", "topic", "Topic", 1, -1])
    thread, _, parent, source = branch[:4]
    _, directory = run(["send", "randall", "desktop:topic",
                        f"Started thread Topic (conversation/{thread})", 1, 2], ["directory"])
    entry = next(row for row in directory if row[0] == thread)

    def origin(member):
        history, live, change = run(["catalog-read", member], ["desktop-catalog", member],
                                    ["member-row", member, entry])
        assert change == next(row for row in live[1] if row[0] == thread)
        assert history == [row[:6] for row in live[1]]
        row = next(row for row in history if row[0] == thread)
        return row[2], row[3], row[5]

    original = origin("jose")
    announcement = original[2]
    assert original[:2] == (1, source) and source and announcement

    def hide(row):
        row[3].remove(symbol("jose"))

    revise("message", hide, source)
    assert origin("jose") == (parent, 0, announcement)
    revise("message", hide, announcement)
    assert origin("jose") == (parent, 0, 0)
    revise("message", lambda row: row[3].append(symbol("jose")), source)
    assert origin("jose") == (parent, source, 0)
    revise("conversation", hide, parent)
    assert origin("jose") == (0, 0, 0)
    assert origin("randall") == original
    print("Passed separate Desktop origin and announcement permissions")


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


# Exercise both upgrades, including graphs that already have observations.
def check_upgrade(root, has_observations):
    global db
    db = Path(root) / f"upgrade-{has_observations}.sqlite"
    edit = ["edit-coworker", "randall", "custom", "assistant", [["model", "example"]]]
    edited, roster, rejected = run(
        edit, ["list-coworkers", "randall"],
        ["edit-coworker", "randall", "invalid", "assistant",
         [["model", "one"], ["model", "two"]]])
    assert edited == ["coworker-edited", "custom", "assistant"]
    actions = dict(roster)
    assert "respond_to--message" in actions["assistant"]
    assert actions["scheduler"] == []
    assert rejected == ["conflict", "invalid", "invalid-edit"]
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
                omit = [symbol("react--message")]
                if not has_observations:
                    omit.extend([symbol("observe--resource"), symbol("assistant/observe")])
                # Bindings store the integration before the action name.
                index = 2 if f[1] == symbol("action_bindings") else 1
                kept = [v for v in values if v[index] not in omit]
                if len(kept) == len(values):
                    continue
                f[2] = ["list", *kept] if kept else None
                removed.add(f[1][1])
        assert len(removed) == (2 if has_observations else 3)
        log.execute("update log set entry=? where position=?",
                    (json.dumps(entry, separators=(",", ":")), pos))

    bad = ["edit-coworker", "randall", "flip", "assistant", [["default", "assistant/observe"]]]
    copy = ["duplicate-coworker", "randall", "copy", "reviewer", "assistant"]
    bad_copy = [*bad[:2], "switch", "reviewer", [["default", "reviewer/assistant/observe"]]]
    rejected, created, rejected_copy, _, jobs = run(
        bad, copy, bad_copy, ["ask", "randall", "post", "@assistant Hello", 1, 1], ["jobs"])
    assert rejected == ["conflict", "flip", "invalid-edit"], rejected
    assert created == ["coworker-created", "copy", "reviewer"], created
    assert rejected_copy == ["conflict", "switch", "invalid-edit"], rejected_copy
    assert len(jobs) == 1
    source = jobs[0][-1]
    pending, delivery = run(["jobs"], ["undelivered", 0, source, "", 1])
    assert pending == jobs and delivery[4] == "example"
    saved, = run(["observations", "assistant", "check", [source, delivery[5], 1, None], 1])
    assert saved[0] == "observed"

    def action(address, fields, *calls):
        return ["worker-action", "assistant", source,
                [source, delivery[5], address, fields, *calls], 1, True]

    observe = "@assistant--observe--resource"
    react = "@assistant--react--message"
    # Retry an omitted reason as explicit null. A supplied note must also survive replay.
    note = "Verified" if has_observations else None
    fields = [["score", 2]]
    submit = action(observe, fields + [["reason", note]])
    first = submit if note else action(observe, fields)
    # A misspelled reason or an extra reaction field must reject the whole call.
    offers, invalid, typo, extra, scored, retried, history = run(
        action(None, None),
        action(observe, [["score", 1], ["score", 2]]),
        action(observe, fields + [["reson", "Verified"]]),
        action(react, [["operation", "add"], ["emoji", "👀"], ["actor", "dan"]], "extra"),
        first, submit, ["observations", "assistant", "history", [source], 1])
    assert offers[0] == 200
    # The private pipe carries each offer and its nested fields as pairs.
    observation, reaction, summary, *intent = (dict(row) for row in offers[1])
    assert summary["address"] == "@assistant--set--conversation_summary"
    assert [offer["address"] for offer in intent] == [
        "@assistant--read--conversation_intent", "@assistant--add--intent_bullet",
        "@assistant--edit--intent_bullet", "@assistant--remove--intent_bullet",
        "@assistant--move--intent_bullet",
        "@scheduler--create--schedule", "@scheduler--list--schedules",
        "@scheduler--get--schedule", "@scheduler--cancel--schedule"]
    assert observation["address"] == observe and reaction["address"] == react
    for offer in (observation, reaction, summary, *intent):
        assert offer["progress"] is None
    for offer in (observation, reaction):
        assert offer["message"] == source and offer["version"] == delivery[5]
    # An unknown field must not turn a malformed summary edit into a read.
    rejected, empty = run(
        action(summary["address"], [["conversation", 1], ["typo", "draft"]]),
        action("@assistant--read--conversation_intent", [["conversation", 1]]))
    assert rejected == [400, "invalid-input"], rejected
    assert empty == [200, [["revision", 0], ["bullets", []]]], empty
    score = dict(dict(observation["input"])["score"])
    assert score == {"type": "integer", "minimum": -3, "maximum": 3, "required": True}
    assert dict(dict(reaction["input"])["operation"])["enum"] == ["add", "remove"]
    assert dict(observation["output"]) == {"grade_ref": "resource", "version_ref": "integer"}
    assert dict(reaction["output"]) == {"checkpoint_ref": "integer"}
    assert invalid == typo == extra == [400, "invalid-input"]
    latest, earlier = history[5]
    assert earlier == saved[2] and latest[3:] == [2, note]
    assert scored == retried and scored[0] == 200
    assert dict(scored[1]) == {"grade_ref": latest[0], "version_ref": latest[2]}

    def change(op, call):
        return action(react, [["operation", op], ["emoji", "👀"]], call)

    add = change("add", "ack")
    remove = change("remove", "undo")
    read = ["reactions", "randall", "check", [source], 1]
    added, active, undone, replay, after, pending, rooms = run(
        add, read, remove, add, read, ["jobs"], ["reaction-history", "randall"])
    assert rooms and all(room == [] for room in rooms), rooms
    assert added[0] == undone[0] == 200 and added == replay
    assert isinstance(dict(added[1])["checkpoint_ref"], int)
    assert active[2] == [["assistant", "👀"]] and after[2] == [] and pending == jobs
    print("Passed assistant action upgrade, add, remove and retry with prior observations =", has_observations)


with tempfile.TemporaryDirectory() as root:
    check_upgrade(root, False)
    check_upgrade(root, True)

# Desktop live updates and reconnects use the same viewer checks.
with tempfile.TemporaryDirectory() as root:
    db = Path(root) / "intent.sqlite"
    saved, = run(["conversation-intent", "randall", "write",
                  ["save", [0, "Purpose", "Not part of the notice"]], 1, 0])
    snapshot = ["desktop-intent-positions", "jose"]
    live = [*snapshot, 1]
    expected = [[1, saved[3], "randall"]]
    assert run(snapshot, live) == [expected, expected]
    revise("conversation", lambda row: field(row, "participants")[2].remove(symbol("randall")), 1)
    anonymous = [[1, saved[3], ""]]
    assert run(snapshot, live) == [anonymous, anonymous]
    revise("conversation", lambda row: row[3].remove(symbol("jose")), 1)
    assert run(snapshot, live) == [[], []]
