"""Create and discover coworkers over a real desktop-v2 connection on a disposable graph."""
import json
import os
from pathlib import Path
import select
import shutil
import socket
import sqlite3
import ssl
import subprocess
import tempfile
import unittest
import uuid
from contextlib import contextmanager

from store_wire import command, data, read_call, reply as read_reply

APP = Path(__file__).resolve().parent
CLI = APP.parents[1] / "coworkers/bin/cwr"


@contextmanager
def store_session(db, role="assistant"):
    """Open one independent writer on a disposable graph."""
    args = [APP.parent / "rbel-log/target/debug/rbel-log", "--project", APP, db, role]
    with subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as process:
        def call(*fields):
            process.stdin.write(command(fields) + "\n")
            process.stdin.flush()
            return read_call(process.stdout.readline())

        if read_call(process.stdout.readline()) != ["ready"]:
            raise RuntimeError("store failed to open")
        yield call


@contextmanager
def running(folder, *options):
    host = subprocess.Popen(
        ["deno", "run", "-A", APP / "io.ts", "chat", "host", folder,
         "--port", "0", "--assistant", *options],
        env={**os.environ, "TEAMWORKLOOP_CODEX_HOME": str(folder.parent)},
        stdout=subprocess.PIPE, text=True,
    )
    try:
        if not select.select([host.stdout], [], [], 120)[0]:
            raise TimeoutError("waiting for host")
        port = int(host.stdout.readline().split()[-1])
        yield port
    finally:
        if host.poll() is None:
            host.terminate()
        host.wait(timeout=30)
        host.stdout.close()


@contextmanager
def client(folder, port, name, *, resume=False):
    invite = json.loads((folder / f"{name}.invite").read_text())
    tls = ssl.create_default_context(cadata=invite["cert"])
    with socket.create_connection(("127.0.0.1", port), timeout=120) as conn, \
            tls.wrap_socket(conn, server_hostname="launch.local") as peer, \
            peer.makefile("rb") as lines:
        login = f"resume-v1 {invite['token']} -" if resume else f"desktop-v2 {invite['token']}"
        peer.sendall((login + "\n").encode())
        welcome = json.loads(lines.readline())
        history = []
        while (frame := json.loads(lines.readline()))[0] != "ready":
            history.append(frame)

        def request(command=None):
            if isinstance(command, str):
                peer.sendall((command + "\n").encode())
                return lines.readline().decode("utf-8")
            line = "list-coworkers" if command is None else json.dumps(command)
            peer.sendall((line + "\n").encode())
            return json.loads(lines.readline())

        yield welcome, request, history, lines


@contextmanager
def connected(folder):
    with running(folder) as port, client(folder, port, "dan") as (welcome, call, _, _):
        yield welcome, call


def capabilities(welcome):
    return next(field for field in welcome
                if isinstance(field, list) and field[:1] == ["capabilities-v1"])


def local_client(root, db):
    # Exercise discovery after a write from a separate local CWR session.
    for name in ("assistant", "pack", "directory", "intent", "cwr"):
        shutil.copy(APP / f"{name}.rbel.md", root)
    with (root / "cwr.rbel.md").open("a") as f:
        f.write("""
```rbel code
(define-function graph-session ()
  ; Match the graph created by chat host --assistant in running().
  (set room-members '(randall dan) coordination-enabled t)
  (cwr/open--session
    (graph-log/open (create--graph t) "log" "launch-v2-coordination-v1") 'randall))
(export graph-session)
```
""")

    def cli(*args):
        return json.loads(subprocess.check_output(
            [CLI, "--graph", db, "--json", "graph", *args], cwd=root))
    return cli


def run_file(source, welcome, request):
    host = APP.parent / "rbel-log/target/debug/rbel-log"
    frames = read_reply(subprocess.check_output(
        [host, ":memory:", APP / "coworker-requests.rbel.md"],
        input=data(source.read_bytes().decode("utf-8")) + "\n",
        cwd=APP.parents[1], text=True))
    events = {"duplicate-coworker": "coworker-created", "edit-coworker": "coworker-edited"}
    replies = []
    for op, *args in frames:
        if op not in capabilities(welcome):
            raise ValueError(f"unsupported operation {op}")
        if op == "list-coworkers":
            reply = request()
            prefix = ["coworkers"]
        else:
            if op == "edit-coworker":
                args[1] = dict(args[1])
            request_id = uuid.uuid4().hex
            reply = request([request_id, op, *args])
            prefix = [events[op], request_id]
        if reply[:-1] != prefix:
            raise ValueError(f"unexpected reply to {op}: {reply}")
        replies.append(reply[-1])
    return replies


class Discovery(unittest.TestCase):
    def test_history_turns(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp) / "room"
            with running(folder):  # Initialize the host certificate and invitations.
                pass
            with store_session(folder / "launch.sqlite", "coordinate-assistant") as store:
                empty = store("create-channel", "dan", "empty", "#empty", 0, 0)[1]
                other = store("create-channel", "dan", "other", "#other", 0, 0)[1]
                for i in range(5):
                    store("send", "dan", str(i), f"message {i}", 1 if i < 2 else other, i + 1)

                def batch(rooms, offset, limit):
                    return store("history-pages", dict(member="dan", conversations=rooms,
                                                       offset=offset, limit=limit))[1:]

                def history(room):
                    return store("history", dict(member="dan", conversation=room))[1:]

                first, last = history(1), history(other)
                self.assertEqual(batch([1, empty, other], 0, 3),
                                 [[1, 0, *first], [empty, 0], [other, 1, last[0]]])
                self.assertEqual(batch([other], 1, 2), [[other, 0, *last[1:]]])
                self.assertEqual(batch([1, other], 1, 1), [[1, 0, first[1]]])
                self.assertEqual(store("history-page", dict(member="dan", conversation=other, offset=1)),
                                 ["history-page", 0, *last[1:]])
            with running(folder) as port, client(folder, port, "dan") as (_, _, frames, _):
                self.assertEqual([(row[6], row[3]) for row in frames if row[0] == "message"],
                                 [(1 if i < 2 else other, f"message {i}") for i in range(5)])

    def test_edit_replay_after_restart(self):
        with tempfile.TemporaryDirectory() as tmp:
            db = Path(tmp) / "room.sqlite"
            edit = ("edit-coworker", "dan", "edit", "assistant")
            fields = {"instructions": "Review", "model": "example", "default": "assistant"}
            with store_session(db) as store:
                self.assertEqual(store(*edit, {**fields, "modle": "typo"}),
                                 ["edit-coworker", "conflict", "edit", "invalid-edit"])
                self.assertEqual(store(*edit, {"default": 1}),
                                 ["edit-coworker", "conflict", "edit", "invalid-edit"])
                receipt = store(*edit, fields)
                self.assertEqual(receipt, ["edit-coworker", "coworker-edited", "edit", "assistant"])
            with store_session(db) as store:
                self.assertEqual(store(*edit, dict(reversed(fields.items()))), receipt)
                self.assertEqual(store(*edit, {"model": "changed"}),
                                 ["edit-coworker", "conflict", "edit", "request-id-conflict"])

    def test_concurrent_branch_changes(self):
        with tempfile.TemporaryDirectory() as tmp:
            db = Path(tmp) / "shared.sqlite"
            with store_session(db) as first:
                parent = first("create", "dan", "parent", "Review", 1, 0)[1]
                with store_session(db) as second:
                    second("archive", "dan", "close", "", parent)
                    self.assertEqual(first("create", "dan", "blocked", "Child", parent, 0),
                                     ["create"])
                    first("restore", "dan", "open", "", parent)
                    child = first("create", "dan", "child", "Child", parent, 0)
                    second("rename", "dan", "title", "Renamed", parent)
                    self.assertEqual(second("create", "dan", "child", "Child", parent, 0),
                                     child)
                    self.assertEqual(child[3], parent)

    def test_same_rbel_file(self):
        source = APP.parent / "runtime-coworkers/builder.rbel"
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            folder = root / "room"
            (root / "local").mkdir()
            local = local_client(root / "local", root / "local.sqlite")
            remote = local_client(root, folder / "launch.sqlite")
            original = local("show-coworker", "assistant")
            expected = local("run", source)
            self.assertEqual(expected[:2], [{"ref": "builder"}] * 2)
            actions = {entry["ref"]: entry["actions"] for entry in expected[2]}
            self.assertIn("respond_to--message", actions["assistant"])
            self.assertEqual(actions["builder"], actions["assistant"])

            with connected(folder) as (welcome, request):
                self.assertEqual(run_file(source, welcome, request), expected)

            with connected(folder) as (_, request):
                self.assertEqual(request(), ["coworkers", local("list-coworkers")])
            builder = local("show-coworker", "builder")
            self.assertEqual(builder["integrations"][0]["instructions"], "Run the tests after each change.")
            self.assertEqual(remote("show-coworker", "builder"), builder)
            for cli in (local, remote):
                self.assertEqual(cli("show-coworker", "assistant"), original)

    def test_request_file_line_endings(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = root / "lines.rbel"
            # Bare CR is part of a comment. CRLF inside a string is literal.
            source.write_bytes(b'; example\r(duplicate-coworker (from assistant) (name extra))\n'
                               b'(edit-coworker (name assistant) (instructions "one\r\ntwo"))\n'
                               b'(list-coworkers)\n')
            local = local_client(root, root / "local.sqlite")
            folder = root / "room"
            remote = local_client(root, folder / "launch.sqlite")
            expected = local("run", source)
            self.assertEqual(len(expected), 2)
            with connected(folder) as (welcome, request):
                self.assertEqual(run_file(source, welcome, request), expected)
            for cli in (local, remote):
                saved = cli("show-coworker", "assistant")
                self.assertEqual(saved["integrations"][0]["instructions"], "one\r\ntwo")

    def test_refresh_and_restart(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            folder = root / "room"
            db = folder / "launch.sqlite"
            cli = local_client(root, db)

            def entries():
                with sqlite3.connect(db) as conn:
                    return conn.execute("SELECT * FROM log ORDER BY position").fetchall()

            with connected(folder) as (welcome, roster):
                self.assertEqual(welcome[:4], ["desktop-v2", "dan", ["randall", "dan"], True])
                self.assertIn("list-coworkers", capabilities(welcome))
                self.assertIn("rbel-list-coworkers", capabilities(welcome))
                people = ('(coworkers ((ref "randall") (actions ("observe--resource" "react--message"))) '
                          '((ref "dan") (actions ("observe--resource" "react--message")))')
                actions = '(actions ("respond_to--message" "observe--resource" "react--message"))'
                initial = f'{people} ((ref "assistant") {actions}) ((ref "scheduler") (actions nil))'
                before = entries()
                self.assertEqual(roster("(list-coworkers)"), initial + ")\n")
                original = cli("list-coworkers")
                self.assertIn({"ref": "assistant", "actions": ["respond_to--message", "observe--resource", "react--message"]}, original)
                self.assertIn({"ref": "scheduler", "actions": []}, original)
                self.assertNotIn("reviewer", [entry["ref"] for entry in original])
                self.assertEqual(roster(), ["coworkers", original])
                self.assertEqual(entries(), before)
                self.assertEqual(cli("duplicate-coworker", "--name", "reviewer",
                                     "--from", "assistant"), {"ref": "reviewer"})
                saved = entries()
                self.assertEqual(saved[:-1], before)
                updated = cli("list-coworkers")
                self.assertEqual(updated, original + [
                    {"ref": "reviewer", "actions": ["respond_to--message", "observe--resource", "react--message"]}])
                self.assertEqual(roster(), ["coworkers", updated])
                self.assertEqual(roster("(list-coworkers)"), initial + f' ((ref "reviewer") {actions}))\n')
                self.assertEqual(entries(), saved)
                # Randall created Reviewer from the CLI. Dan edits it over TLS.
                edit = ["dan-edit", "edit-coworker", "reviewer", {"model": "recording-model"}]
                self.assertEqual(roster(edit), ["coworker-edited", "dan-edit", {"ref": "reviewer"}])
                saved = entries()
            with connected(folder) as (_, roster):
                self.assertEqual(roster(), ["coworkers", updated])
                route = cli("show-coworker", "reviewer")["integrations"][0]
                self.assertEqual(route["model"], "recording-model")
                self.assertEqual(entries(), saved)


    def test_member_upgrades(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp) / "room"
            with connected(folder) as (_, request):
                for name in ("justin", "jose"):
                    self.assertEqual(request([name, "duplicate-coworker", name, "assistant"]),
                                     ["conflict", name, "reserved-coworker"])
                self.assertEqual(request(["ok", "duplicate-coworker", "reviewer", "assistant"]),
                                 ["coworker-created", "ok", {"ref": "reviewer"}])
                old = request(["post", "Before joining", 1])[1][2]
                self.assertEqual(request(["ack", "reactions", [1, old, "add", "👍"]])[0], "reacted")
            for name in ("justin", "jose"):
                subprocess.run(["deno", "run", "-A", APP / "io.ts", "add_member", folder, name],
                               check=True, timeout=180)
                self.assertTrue((folder / f"{name}.invite").exists())

            with running(folder) as port, client(folder, port, "jose") as (_, request, _, _):
                denied = ["reaction-error", "old", "denied"]
                self.assertEqual(request(["old", "reactions", [1, old]]), denied)
                self.assertEqual(request(["old", "reactions", [1, old, "add", "👍"]]), denied)
                new = request(["new", "After joining", 1])[1][2]
                read = ["read", "reactions", [1, new]]
                self.assertEqual(request(read), ["reactions", "read", []])
                self.assertEqual(request(["ack", "reactions", [1, new, "add", "👀"]])[0], "reacted")
                self.assertEqual(request(read), ["reactions", "read", [["jose", "👀"]]])

            # On reconnect, only the post written after joining has a snapshot.
            with running(folder) as port, client(folder, port, "jose") as (_, request, _, _):
                snapshot = json.loads(request("subscribe-reactions"))
                self.assertEqual(snapshot, ["reaction-state", 1, new, [["jose", "👀"]]])
                self.assertEqual(request(read), ["reactions", "read", [["jose", "👀"]]])

    def test_rbel_duplicate(self):
        source = APP.parent / "runtime-coworkers/builder.rbel"
        duplicate = source.read_text().splitlines()[0]
        create = f'(request "copy-1" {duplicate})'
        created = '(coworker-created (id "copy-1") (ref "builder"))\n'
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            folder = root / "room"
            db = folder / "launch.sqlite"
            cli = local_client(root, db)

            def position():
                with sqlite3.connect(db) as conn:
                    return conn.execute("SELECT count(*) FROM log").fetchone()[0]

            with connected(folder) as (welcome, request):
                self.assertIn("rbel-duplicate-coworker", capabilities(welcome))
                original = cli("show-coworker", "assistant")
                before = position()
                for bad in ["(request)", create + " " + create, create[:-1], create.replace("copy-1", "")]:
                    self.assertEqual(request(bad), '(conflict (reason "invalid-request"))\n')
                self.assertEqual(request('(request "bad" (duplicate-coworker (name builder)))'),
                                 '(conflict (id "bad") (reason "invalid-coworker"))\n')
                self.assertEqual(position(), before)
                self.assertEqual(request(create), created)
                edit = ["edit-1", "edit-coworker", "builder", {"instructions": "Run the tests."}]
                self.assertEqual(request(edit), ["coworker-edited", "edit-1", {"ref": "builder"}])
                self.assertEqual(position(), before + 2)

            with connected(folder) as (_, request):
                self.assertEqual(request(create), created)
                self.assertEqual(request('(request "copy-1" (duplicate-coworker (name builder) (from assistant)))'),
                                 created)
                self.assertEqual(request(["copy-1", "duplicate-coworker", "builder", "assistant"]),
                                 ["coworker-created", "copy-1", {"ref": "builder"}])
                self.assertEqual(request(create.replace("builder", "other")),
                                 '(conflict (id "copy-1") (reason "request-id-conflict"))\n')
                self.assertEqual(position(), before + 2)
                builder = cli("show-coworker", "builder")
                self.assertEqual(builder["integrations"][0]["instructions"], "Run the tests.")
                self.assertEqual(cli("show-coworker", "assistant"), original)

    def test_connected_creation(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp) / "room"
            db = folder / "launch.sqlite"

            def entries():
                with sqlite3.connect(db) as conn:
                    return conn.execute("SELECT * FROM log ORDER BY position").fetchall()

            cli = local_client(Path(tmp), db)
            create = ["request-1", "duplicate-coworker", "reviewer", "assistant"]
            created = ["coworker-created", "request-1", {"ref": "reviewer"}]
            with running(folder) as port, client(folder, port, "dan") as a, \
                    client(folder, port, "randall") as b:
                welcome, dan, history, _ = a
                _, randall, _, lines = b
                self.assertIn("duplicate-coworker", capabilities(welcome))
                self.assertEqual(dan(), randall())
                original = dan()[1]
                self.assertTrue(dan("(list-coworkers)").startswith("(coworkers "))
                message = dan(["post-1", "Existing message", 1])
                self.assertEqual(message[0], "message")
                broadcast = json.loads(lines.readline())
                self.assertEqual(broadcast[1], message[1])
                before = entries()
                self.assertEqual(dan(create), created)
                # Edit on this connection before sending any message to Reviewer.
                edit = ["edit-1", "edit-coworker", "reviewer",
                        {"instructions": "Check restart", "model": "recording-model"}]
                edited = ["coworker-edited", "edit-1", {"ref": "reviewer"}]
                self.assertEqual(dan([*edit[:3], [["model", "unexpected"]]]),
                                 ["conflict", "edit-1", "invalid-coworker"])
                self.assertEqual(dan(edit), edited)
                saved = entries()
                self.assertEqual(saved[:-2], before)
                self.assertIn("Check restart", saved[-1][1])
                self.assertEqual(dan(edit), edited)
                self.assertEqual(dan([*edit[:3], {"model":"changed"}]),
                                 ["conflict", "edit-1", "request-id-conflict"])
                self.assertEqual(dan(["invalid-edit", "edit-coworker", "reviewer", {"default":"missing"}]),
                                 ["conflict", "invalid-edit", "unknown-integration"])
                self.assertEqual(dan(create), created)
                expected = ["coworkers", original + [
                    {"ref": "reviewer", "actions": ["respond_to--message", "observe--resource", "react--message"]}]]
                self.assertEqual(dan(), expected)
                self.assertEqual(randall(), expected)
                # A different caller cannot replay Dan's receipt.
                self.assertEqual(randall(create), ["conflict", "request-1", "duplicate-coworker"])
                for name, source in [("other", "assistant"), ("reviewer", "dan")]:
                    self.assertEqual(dan([*create[:2], name, source]),
                                     ["conflict", "request-1", "request-id-conflict"])
                self.assertEqual(dan(["invalid", "duplicate-coworker", "two words", "assistant"]),
                                 ["conflict", "invalid", "invalid-coworker"])
                self.assertEqual(dan(["bad", "duplicate-coworker", "other", "missing"]),
                                 ["conflict", "bad", "unknown-coworker"])
                self.assertEqual(entries(), saved)
            with running(folder) as port, client(folder, port, "dan") as a, \
                    client(folder, port, "randall") as b:
                _, dan, recovered, _ = a
                self.assertEqual(dan(edit), edited)
                self.assertEqual(dan(create), created)
                self.assertEqual(dan(), expected)
                self.assertEqual(b[1](), expected)
                route = cli("show-coworker", "reviewer")["integrations"][0]
                self.assertEqual((route["instructions"], route["model"]), ("Check restart", "recording-model"))
                # Paged replay sends the entire catalog before the first message.
                self.assertEqual(recovered, history + [broadcast])
                self.assertEqual(entries(), saved)


if __name__ == "__main__":
    unittest.main()
