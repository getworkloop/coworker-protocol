"""Invite a copy and address both coworkers through the RBel graph protocol."""
from contextlib import closing
import json
import os
from pathlib import Path
import re
import shlex
import sqlite3
import tempfile
import unittest
from unittest.mock import patch

from test_coworkers import APP, local_client, running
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
                self.check_directory(root, folder)
                self.check_upgrade(root, folder)

    def check_directory(self, root, folder):
        cli = local_client(root, folder / "launch.sqlite")
        with (root / "cwr.rbel.md").open("a") as project:
            project.write("""
```rbel code
(with (host (project/graph-session)
       graph (second (cwr/resolve--session host))
       builder (cwr/open--session graph 'builder)
       general (cwr/read--resource builder (cwr/create--ref graph 'conversation 1))
       directory (record/get general 'directory_ref))
  (unless (record/get (cwr/read--resource host directory) 'directory)
    (error 'missing-channel-directory))
  (when (or (record/get general 'directory)
            (safe (cwr/read--resource builder directory)))
    (error 'shared-channel-directory)))
```
""")
        self.assertIn("builder", [member["ref"] for member in cli("list-coworkers")])

    def check_upgrade(self, root, folder):
        checkpoint = folder / "codex-1.json"
        state = json.loads(checkpoint.read_text())
        state.pop("tools")
        checkpoint.write_text(json.dumps(state))
        with running(folder) as port, graph(folder, port) as (send, receive):
            send('(request "upgrade" (send-message (conversation 1) (text "@assistant hello")))')
            self.assertIn('(author "dan")', receive())
            self.assertIn('(author "assistant")', receive())
            last = json.loads((root / "last").read_text())
            self.assertNotEqual(state["id"], last["threadId"])
            self.assertIn("Shared after joining", last["seen"])
            self.assertNotIn("Before invitation", last["seen"])
            self.assertNotIn("before joining", last["seen"])

    def check_room(self, root, folder):
        def position():
            with closing(sqlite3.connect(folder / "launch.sqlite")) as db:
                return db.execute("select count(*) from log").fetchone()[0]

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
                    before = position()
                    self.assertIn("invalid-recipient", request("bad", "invite-coworker (name nobody) (conversation 1)"))
                    self.assertEqual(position(), before)
                before = position()
                self.assertEqual(request("invite", "invite-coworker (name builder) (conversation 1)"),
                                 '(coworker-invited (id "invite") (ref "builder") (conversation 1))')
                self.assertIn("request-id-conflict", request("invite", f"invite-coworker (name builder) (conversation {other})"))
                self.assertEqual(position(), before + (0 if phase else 1))
                if not phase:
                    self.assertIn("#later", request("later", 'create-channel (name "#later")'))
                    post("shared", "Shared after joining")
                post(f"outside-{phase}", "@builder outside", other)
                for i, actor in enumerate(["builder", "assistant", "builder"]):
                    row = post(f"turn-{phase}-{i}", f"@{actor} hello")
                    reply = receive()
                    self.assertIn(f'(author "{actor}")', reply)
                    self.assertIn("Reviewed the launch.", reply)
                    self.assertIn(row.split("(ref ")[1].split(")")[0], reply.split("(source ")[1])
                    last = json.loads((root / "last").read_text())
                    self.assertEqual(last["threadId"], sessions.setdefault(actor, last["threadId"]))
                    instructions = (root / "request").read_text()
                    if actor == "builder":
                        self.assertEqual(instructions, "Build things.")
                        self.assertIn("Shared after joining", last["seen"])
                        self.assertNotIn("Before invitation", last["seen"])
                        self.assertNotIn("outside", last["seen"])
                        self.assertNotIn("before joining", last["seen"])
                        if i == 2:
                            self.assertIn("Reviewed the launch.", last["seen"])
                    else:
                        self.assertNotIn("Build things.", instructions)
                self.assertNotEqual(sessions["assistant"], sessions["builder"])
                self.assertEqual(len((root / "calls").read_text().splitlines()), 3 * (phase + 1))


if __name__ == "__main__":
    unittest.main()
