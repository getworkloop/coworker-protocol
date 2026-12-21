"""Invite a copy and address both coworkers through the RBel graph protocol."""
import json
import os
from pathlib import Path
import re
import shlex
import tempfile
import unittest
from unittest.mock import patch

from test_coworkers import APP, running
from test_rbel_protocol import graph


class Invitation(unittest.TestCase):
    def test_two_responders(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            folder = root / "room"
            fake = root / "codex"
            fake.write_text("#!/bin/sh\nexec deno run -A " +
                            shlex.quote(str(APP / "fake_codex.ts")) + ' "$@"\n')
            fake.chmod(0o700)
            with patch.dict(os.environ, PATH=tmp + os.pathsep + os.environ["PATH"]):
                self.check_room(root, folder)

    def check_room(self, root, folder):
        sessions = {}
        for phase in range(2):
            with running(folder) as port, graph(folder, port) as (send, receive):
                def request(key, body):
                    send(f'(request "{key}" ({body}))')
                    return receive()

                def post(key, text, room=1):
                    row = request(key, f'send-message (conversation {room}) (text "{text}")')
                    self.assertIn('(author "dan")', row)
                    return row

                if not phase:
                    post("first", "Before invitation")
                    self.assertIn("coworker-created", request("copy", "duplicate-coworker (from assistant) (name builder)"))
                    self.assertIn("coworker-edited", request("edit", 'edit-coworker (name builder) (instructions "Build things.")'))
                    post("not-yet", "@builder before joining")
                    row = request("channel", 'create-channel (name "#other")')
                    self.assertIn("#other", row)
                    other = int(re.search(r"\d+", row)[0])
                    self.assertIn("invalid-recipient", request("bad", "invite-coworker (name nobody) (conversation 1)"))
                self.assertEqual(request("invite", "invite-coworker (name builder) (conversation 1)"),
                                 '(coworker-invited (id "invite") (ref "builder") (conversation 1))')
                self.assertIn("request-id-conflict", request("invite", f"invite-coworker (name builder) (conversation {other})"))
                post(f"outside-{phase}", "@builder outside", other)
                for i, actor in enumerate(["builder", "assistant", "builder"]):
                    row = post(f"turn-{phase}-{i}", f"@{actor} hello")
                    reply = receive()
                    self.assertIn(f'(author "{actor}")', reply)
                    self.assertIn("Reviewed the launch.", reply)
                    self.assertIn(row.split("(ref ")[1].split(")")[0], reply.split("(source ")[1])
                    last = json.loads((root / "last").read_text())
                    self.assertEqual(last["threadId"], sessions.setdefault(actor, last["threadId"]))
                    self.assertEqual("Build things." in (root / "request").read_text(), actor == "builder")
                    if actor == "builder":
                        self.assertNotIn("Before invitation", last["seen"])
                        self.assertNotIn("outside", last["seen"])
                        self.assertNotIn("before joining", last["seen"])
                        if i == 2:
                            self.assertIn("Reviewed the launch.", last["seen"])
                self.assertNotEqual(sessions["assistant"], sessions["builder"])
                self.assertEqual(len((root / "calls").read_text().splitlines()), 3 * (phase + 1))


if __name__ == "__main__":
    unittest.main()
