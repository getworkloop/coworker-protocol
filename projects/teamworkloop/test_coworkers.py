"""Discover coworkers over a real desktop-v2 connection on a disposable graph."""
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
def connected(folder):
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
        invite = json.loads((folder / "dan.invite").read_text())
        tls = ssl.create_default_context(cadata=invite["cert"])
        with socket.create_connection(("127.0.0.1", port), timeout=120) as conn, \
                tls.wrap_socket(conn, server_hostname="launch.local") as peer, \
                peer.makefile("rb") as lines:
            peer.sendall(f"desktop-v2 {invite['token']}\n".encode())
            welcome = json.loads(lines.readline())
            while json.loads(lines.readline())[0] != "ready":
                pass

            def roster():
                peer.sendall(b"list-coworkers\n")
                return json.loads(lines.readline())

            yield welcome, roster
    finally:
        if host.poll() is None:
            host.terminate()
        host.wait(timeout=30)
        host.stdout.close()


class Discovery(unittest.TestCase):
    def test_refresh_and_restart(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            folder = root / "room"
            db = folder / "launch.sqlite"
            # A separate local CWR session writes the registration. The TLS
            # client can only request the roster for its authenticated graph.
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


if __name__ == "__main__":
    unittest.main()
