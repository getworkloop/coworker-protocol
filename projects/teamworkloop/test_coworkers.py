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
from contextlib import contextmanager

APP = Path(__file__).resolve().parent
CLI = APP.parents[1] / "coworkers/bin/cwr"


@contextmanager
def running(folder):
    host = subprocess.Popen(
        ["deno", "run", "-A", APP / "io.ts", "chat", "host", folder,
         "--port", "0", "--assistant"],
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
def client(folder, port, name):
    invite = json.loads((folder / f"{name}.invite").read_text())
    tls = ssl.create_default_context(cadata=invite["cert"])
    with socket.create_connection(("127.0.0.1", port), timeout=120) as conn, \
            tls.wrap_socket(conn, server_hostname="launch.local") as peer, \
            peer.makefile("rb") as lines:
        peer.sendall(f"desktop-v2 {invite['token']}\n".encode())
        welcome = json.loads(lines.readline())
        history = []
        while (frame := json.loads(lines.readline()))[0] != "ready":
            history.append(frame)

        def request(command=None):
            line = "list-coworkers" if command is None else json.dumps(command)
            peer.sendall((line + "\n").encode())
            return json.loads(lines.readline())

        yield welcome, request, history, lines


@contextmanager
def connected(folder):
    with running(folder) as port, client(folder, port, "dan") as (welcome, call, _, _):
        yield welcome, call


class Discovery(unittest.TestCase):
    def test_refresh_and_restart(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            folder = root / "room"
            db = folder / "launch.sqlite"
            # Exercise discovery after a write from a separate local CWR session.
            for name in ("assistant", "pack", "directory", "cwr"):
                shutil.copy(APP / f"{name}.rbel.md", root)
            with (root / "cwr.rbel.md").open("a") as f:
                f.write("""
```rbel code
(define-function project/graph-session ()
  (set launch/people '(randall dan))
  (cwr/open--session (graph-log/open (launch/graph t) "log" "launch-v2") 'randall))
```
""")

            def cli(*args):
                return json.loads(subprocess.check_output(
                    [CLI, "--graph", db, "--json", "graph", *args], cwd=root))

            def entries():
                with sqlite3.connect(db) as conn:
                    return conn.execute("SELECT * FROM log ORDER BY position").fetchall()

            with connected(folder) as (welcome, roster):
                self.assertEqual(welcome[:4], ["desktop-v2", "dan", ["randall", "dan"], True])
                self.assertIn("list-coworkers", welcome[-1])
                before = entries()
                original = cli("list-coworkers")
                self.assertIn({"ref": "assistant", "actions": ["respond_to--message"]}, original)
                self.assertNotIn("reviewer", [entry["ref"] for entry in original])
                self.assertEqual(roster(), ["coworkers", original])
                self.assertEqual(entries(), before)
                self.assertEqual(cli("create-coworker", "--name", "reviewer",
                                     "--integration", "assistant"), {"ref": "reviewer"})
                saved = entries()
                self.assertEqual(saved[:-1], before)
                updated = cli("list-coworkers")
                self.assertEqual(updated, original + [
                    {"ref": "reviewer", "actions": ["respond_to--message"]}])
                self.assertEqual(roster(), ["coworkers", updated])
                self.assertEqual(entries(), saved)
            with connected(folder) as (_, roster):
                self.assertEqual(roster(), ["coworkers", updated])
                self.assertEqual(entries(), saved)


    def test_member_upgrades(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp) / "room"
            with connected(folder) as (_, request):
                for name in ("justin", "jose"):
                    self.assertEqual(request([name, "create-coworker", name, "assistant"]),
                                     ["conflict", name, "reserved-coworker"])
                self.assertEqual(request(["ok", "create-coworker", "reviewer", "assistant"]),
                                 ["coworker-created", "ok", {"ref": "reviewer"}])
            for name in ("justin", "jose"):
                subprocess.run(["deno", "run", "-A", APP / "io.ts", "add_member", folder, name],
                               check=True, timeout=180)
                self.assertTrue((folder / f"{name}.invite").exists())

    def test_connected_creation(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp) / "room"
            db = folder / "launch.sqlite"

            def entries():
                with sqlite3.connect(db) as conn:
                    return conn.execute("SELECT * FROM log ORDER BY position").fetchall()

            create = ["request-1", "create-coworker", "reviewer", "assistant"]
            created = ["coworker-created", "request-1", {"ref": "reviewer"}]
            with running(folder) as port, client(folder, port, "dan") as a, \
                    client(folder, port, "randall") as b:
                welcome, dan, history, _ = a
                _, randall, _, lines = b
                self.assertIn("create-coworker", welcome[-1])
                self.assertEqual(dan(), randall())
                original = dan()[1]
                message = dan(["post-1", "Existing message", 1])
                self.assertEqual(message[0], "message")
                broadcast = json.loads(lines.readline())
                self.assertEqual(broadcast[1], message[1])
                before = entries()
                self.assertEqual(dan(create), created)
                saved = entries()
                self.assertEqual(saved[:-1], before)
                self.assertEqual(dan(create), created)
                expected = ["coworkers", original + [
                    {"ref": "reviewer", "actions": ["respond_to--message"]}]]
                self.assertEqual(dan(), expected)
                self.assertEqual(randall(), expected)
                # A different caller cannot replay Dan's receipt.
                self.assertEqual(randall(create), ["conflict", "request-1", "duplicate-coworker"])
                for name, source in [("other", "assistant"), ("reviewer", "dan")]:
                    self.assertEqual(dan([*create[:2], name, source]),
                                     ["conflict", "request-1", "request-id-conflict"])
                self.assertEqual(dan(["invalid", "create-coworker", "two words", "assistant"]),
                                 ["conflict", "invalid", "invalid-coworker"])
                self.assertEqual(dan(["bad", "create-coworker", "other", "missing"]),
                                 ["conflict", "bad", "unknown-integration"])
                self.assertEqual(entries(), saved)
            with running(folder) as port, client(folder, port, "dan") as a, \
                    client(folder, port, "randall") as b:
                _, dan, recovered, _ = a
                self.assertEqual(dan(create), created)
                self.assertEqual(dan(), expected)
                self.assertEqual(b[1](), expected)
                self.assertEqual(recovered, history[:1] + [broadcast] + history[1:])
                self.assertEqual(entries(), saved)


if __name__ == "__main__":
    unittest.main()
