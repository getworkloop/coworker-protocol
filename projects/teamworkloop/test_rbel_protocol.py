"""Send the Builder file and a terminal message over RBel on a disposable graph."""
from contextlib import contextmanager
import json
from pathlib import Path
import socket
import sqlite3
import subprocess
import ssl
import time
import tempfile
import unittest

from test_coworkers import APP, client, local_client, running


@contextmanager
def connect(folder, port, protocol, member):
    invitation = json.loads((folder / f"{member}.invite").read_text())
    tls = ssl.create_default_context(cadata=invitation["cert"])
    with socket.create_connection(("127.0.0.1", port), timeout=90) as conn, \
            tls.wrap_socket(conn, server_hostname="launch.local") as peer, \
            peer.makefile("rb") as stream:
        def send(line):
            peer.sendall((line + "\n").encode())

        def receive():
            line = stream.readline()
            if not line.endswith(b"\n"):
                raise EOFError("missing RBel response")
            return line[:-1].decode()

        send(f"{protocol} {invitation['token']}")
        yield send, receive


@contextmanager
def graph(folder, port):
    with connect(folder, port, "cwr-rbel-v1", "dan") as (send, receive):
        assert receive().startswith('(desktop-v2 (member "dan")')
        while (line := receive()) != "(ready)":
            assert line.startswith(("(conversation ", "(message ")), line
        yield send, receive


class Protocol(unittest.TestCase):
    def test_read_positions_across_devices(self):
        def control(command):
            subprocess.run(["deno", "run", "-A", APP / "status.ts", folder, command],
                           check=True, stdout=subprocess.PIPE, timeout=30)

        def subscribe(send, receive):
            send("subscribe-reads")
            send("subscribe-stop")
            positions = {}
            while (row := json.loads(receive())) != ["stops-ready"]:
                if row[0] == "read-position":
                    positions[row[1]] = row[2]
            return positions[1]

        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp) / "room"
            with running(folder, "--control") as port, client(folder, port, "randall") as (_, post, _, _):
                first, second, third = [post([str(i), "post", 1])[1][2] for i in range(3)]
                with graph(folder, port) as (send, receive), \
                        connect(folder, port, "desktop-v2", "dan") as (desktop, reply), \
                        connect(folder, port, "desktop-v2", "randall") as (other, check):
                    for read in (reply, check):
                        while json.loads(read())[0] != "ready":
                            pass
                    self.assertEqual(subscribe(desktop, reply), 0)
                    self.assertEqual(subscribe(other, check), 0)
                    send("(subscribe-reads)")
                    send("(subscribe-stop)")
                    while receive() != "(stops-ready)":
                        pass

                    send('(request "bad" (read-through (conversation 1)))')
                    self.assertIn("invalid-request", receive())
                    send(f'(request "a" (read-through (message {first}) (conversation 1)))')
                    self.assertEqual(receive(), f'(read-position (conversation 1) (message {first}) (id "a"))')
                    self.assertEqual(json.loads(reply()), ["read-position", 1, first, None])
                    desktop(json.dumps(["b", "read", 1, "read-through", second]))
                    self.assertEqual(json.loads(reply()), ["read-position", 1, second, "b"])
                    self.assertEqual(receive(), f'(read-position (conversation 1) (message {second}) (id null))')
                    # A receipt on the other member's socket also detects any leaked updates before it.
                    other(json.dumps(["c", "read", 1, "read-through", 0]))
                    self.assertEqual(json.loads(check()), ["read-position", 1, 0, "c"])

                    control("drain")
                    send(f'(request "d" (read-through (conversation 1) (message {third})))')
                    self.assertEqual(receive(), f'(read-position (conversation 1) (message {second}) (id "d") (reason "maintenance"))')
                    desktop(json.dumps(["e", "read", 1, "read-through", third]))
                    self.assertEqual(json.loads(reply()), ["read-position", 1, second, "e", "maintenance"])
                    control("resume")
                    # A JSON object must never bypass the Desktop frame checks.
                    desktop(json.dumps({"operation": "read-through", "conversation": 1,
                                        "message": third, "receipt": "fake"}))
                    with self.assertRaises(EOFError):
                        reply()
            with running(folder) as port, connect(folder, port, "desktop-v2", "dan") as (send, receive):
                while json.loads(receive())[0] != "ready":
                    pass
                self.assertEqual(subscribe(send, receive), second)
                send(json.dumps(["missing", "read", 1, "read-through", third + 999]))
                self.assertEqual(json.loads(receive()), ["read-position", 1, second, "missing"])

    def test_nonpositive_message_numbers(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp) / "room"
            with running(folder) as port:
                for protocol in ("desktop-v2", "cwr-rbel-v1"):
                    with self.subTest(protocol=protocol), connect(folder, port, protocol, "dan") as (send, receive):
                        named = protocol == "cwr-rbel-v1"
                        while receive() != ("(ready)" if named else '["ready"]'):
                            pass
                        send("(subscribe-reads)" if named else "subscribe-reads")
                        send("(subscribe-stop)" if named else "subscribe-stop")
                        while receive() != ("(stops-ready)" if named else '["stops-ready"]'):
                            pass
                        for number in (0, -1, 999):
                            if named:
                                send(f'(request "r" (read-through (conversation 1) (message {number})))')
                                self.assertEqual(receive(), '(read-position (conversation 1) (message 0) (id "r"))')
                                send(f'(request "s" (stop (conversation 1) (message {number})))')
                                self.assertEqual(receive(), '(stop-result (id "s") (status "denied"))')
                            else:
                                send(json.dumps(["r", "read", 1, "read-through", number]))
                                self.assertEqual(json.loads(receive()), ["read-position", 1, 0, "r"])
                                send(json.dumps(["s", "stop", 1, "stop", number]))
                                self.assertEqual(json.loads(receive()), ["stop-result", "s", "denied"])

    def test_requests(self):
        duplicate, edit, roster = (APP.parent / "runtime-coworkers/builder.rbel").read_text().splitlines()
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            folder = root / "room"
            db = folder / "launch.sqlite"
            cli = local_client(root, db)

            def position():
                with sqlite3.connect(db) as conn:
                    return conn.execute("SELECT COUNT(*) FROM log").fetchone()[0]

            with running(folder) as port, graph(folder, port) as (send, receive):
                original = cli("show-coworker", "assistant")
                before = position()
                send('(request "copy" (duplicate-coworker (name builder) (name other) (from assistant)))')
                self.assertIn("invalid-request", receive())
                send(f'(request "copy" {duplicate})')
                created = '(coworker-created (id "copy") (ref "builder"))'
                self.assertEqual(receive(), created)
                send(f'(request "edit" {edit})')
                self.assertEqual(receive(), '(coworker-edited (id "edit") (ref "builder"))')
                send(roster)
                members = receive()
                self.assertTrue(members.startswith("(coworkers "), members)
                self.assertEqual(members.count('(ref "builder")'), 1)
                self.assertEqual(position(), before + 2)

            with running(folder) as port, graph(folder, port) as (send, receive):
                send('(request "copy" (duplicate-coworker (name builder) (from assistant)))')
                self.assertEqual(receive(), created)
                with client(folder, port, "dan") as (_, legacy, _, _):
                    self.assertEqual(legacy(["copy", "duplicate-coworker", "builder", "assistant"]),
                                     ["coworker-created", "copy", {"ref": "builder"}])
                send('(request "copy" (duplicate-coworker (name other) (from assistant)))')
                self.assertEqual(receive(), '(conflict (id "copy") (reason "request-id-conflict"))')
                self.assertEqual(position(), before + 2)
                send('(request "channel-1" (create-channel (name "#design")))')
                self.assertIn('"#design"', receive())

            self.assertEqual(cli("show-coworker", "builder")["integrations"][0]["instructions"],
                             "Run the tests after each change.")
            self.assertEqual(cli("show-coworker", "assistant"), original)

    def test_queued_terminal_message(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp) / "room"
            with running(folder) as port, graph(folder, port) as (send, receive):
                with sqlite3.connect(folder / "launch.sqlite") as db:
                    with connect(folder, port, "terminal-rbel-v1", "randall") as (post, reply):
                        self.assertTrue(reply().startswith('(array "joined" "randall"'))
                        # Hold the first write so the next line waits behind it until after close.
                        db.execute("BEGIN IMMEDIATE")
                        post('"First"')
                        post('(text "Hello" cr "" lf "🌏")')
                    time.sleep(0.25)
                self.assertIn('(text "First")', receive())
                self.assertIn('(text (text "Hello" cr "" lf "🌏"))', receive())


if __name__ == "__main__":
    unittest.main()
