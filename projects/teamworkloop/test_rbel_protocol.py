"""Send the Builder file and a terminal message over RBel on a disposable graph."""
from contextlib import contextmanager
import json
from pathlib import Path
import socket
import ssl
import tempfile
import unittest

from test_coworkers import APP, local_client, running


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


class Protocol(unittest.TestCase):
    def test_requests(self):
        duplicate, edit, roster = (APP.parent / "runtime-coworkers/builder.rbel").read_text().splitlines()
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            folder = root / "room"
            cli = local_client(root, folder / "launch.sqlite")
            with running(folder) as port, connect(folder, port, "cwr-rbel-v1", "dan") as (send, receive):
                self.assertTrue(receive().startswith('(desktop-v2 (member "dan")'))
                while (line := receive()) != "(ready)":
                    self.assertTrue(line.startswith("(conversation "), line)
                send('(request "copy" (duplicate-coworker (name builder) (name other) (from assistant)))')
                self.assertIn('invalid-request', receive())
                for key, form, event in [("copy", duplicate, "created"), ("edit", edit, "edited"),
                                         ("copy", duplicate, "created")]:
                    send(f'(request "{key}" {form})')
                    self.assertEqual(receive(), f'(coworker-{event} (id "{key}") (ref "builder"))')
                send(roster)
                members = receive()
                self.assertTrue(members.startswith("(coworkers "), members)
                self.assertEqual(members.count('("ref" "builder")'), 1)
                with connect(folder, port, "terminal-rbel-v1", "randall") as (post, reply):
                    self.assertTrue(reply().startswith('(array "joined" "randall"'))
                    post('(text "Hello" cr "" lf "🌏")')
                    self.assertEqual(reply(), '(array "randall" (text "Hello" cr "" lf "🌏"))')
                    self.assertIn('(text (text "Hello" cr "" lf "🌏"))', receive())
                send('(request "channel-1" (create-channel (name "#design")))')
                self.assertIn('"#design"', receive())
            instructions = "Run the tests after each change."
            self.assertEqual(cli("show-coworker", "builder")["integrations"][0]["instructions"], instructions)
            self.assertNotEqual(cli("show-coworker", "assistant")["integrations"][0]["instructions"], instructions)


if __name__ == "__main__":
    unittest.main()
