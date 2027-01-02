"""Exercise the action tools through a branch-only responder and a shared parent."""
import os
from pathlib import Path
import re
import shlex
import tempfile
import unittest
from unittest.mock import patch

from store_wire import data
from test_coworkers import APP, running
from test_rbel_protocol import graph


class Participant(unittest.TestCase):
    def run_room(self, check):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            folder = root / "room"
            fake = root / "codex"
            fake.write_text("#!/bin/sh\nexec deno run -A " +
                            shlex.quote(str(APP / "fake_codex.ts")) + ' "$@"\n')
            fake.chmod(0o700)
            with patch.dict(os.environ, TEAMWORKLOOP_UUID_REFS="0", PATH=tmp + os.pathsep + os.environ["PATH"]):
                with running(folder) as port, graph(folder, port) as (send, receive):
                    check(root, send, receive)

    def test_parent(self):
        self.run_room(self.check_edits)

    def test_scheduling(self):
        self.run_room(self.check_scheduling)

    def check_scheduling(self, root, send, receive):
        count = 0

        def invoke(address="", **fields):
            nonlocal count
            count += 1
            (root / "action").write_text(data([address, fields]))
            send(f'(request "turn-{count}" (send-message (conversation 1) '
                 '(text "@assistant test participant action")))')
            self.assertIn('(author "dan")', receive())
            response = receive()
            self.assertIn('(author "assistant")', response)
            return response

        offers = invoke()
        self.assertIn("@scheduler--list--schedules", offers)
        self.assertIn("@notifications--register--watch", offers)
        create = "@scheduler--create--schedule"
        plan = dict(due_ms=4102444800000, instruction="check")
        for extra in (dict(owner="randall"), dict(conversation=2), dict(interval_ms=1)):
            self.assertIn("invalid-input", invoke(create, **plan, **extra))
        self.assertIn("expected-future-time", invoke(create, due_ms=1, instruction="late"))
        receipt = invoke(create, **plan, interval_ms=60000)
        self.assertIn("pending", receipt)
        key = re.search(r"chat:\d+", receipt)[0]
        self.assertIn(key, invoke("@scheduler--list--schedules"))
        self.assertIn("check", invoke("@scheduler--get--schedule", id=key))
        self.assertIn("cancelled", invoke("@scheduler--cancel--schedule", id=key))
        self.assertNotIn(key, invoke("@scheduler--list--schedules"))

    def check_edits(self, root, send, receive):
        count = 0

        def request(body):
            nonlocal count
            count += 1
            send(f'(request "test-{count}" ({body}))')
            return receive()

        self.assertIn('coworker-created', request('duplicate-coworker (from assistant) (name builder)'))
        row = request('create-branch (parent 1) (title "Work") (source 0)')
        self.assertTrue(row.startswith("(conversation "), row)
        branch = int(re.search(r'\d+', row)[0])
        self.assertIn('coworker-invited', request(f'invite-coworker (name builder) (conversation {branch})'))

        def invoke(address="", **fields):
            (root / "action").write_text(data([address, fields]))
            post = request(f'send-message (conversation {branch}) (text "@builder test participant action")')
            self.assertIn('(author "dan")', post)
            reply = receive()
            self.assertIn('(author "builder")', reply)
            return reply

        summary = "@builder--set--conversation_summary"
        intent = "@builder--read--conversation_intent"
        add = "@builder--add--intent_bullet"
        edit = "@builder--edit--intent_bullet"
        remove = "@builder--remove--intent_bullet"
        move = "@builder--move--intent_bullet"
        offers = invoke()
        for address in (summary, intent, add, edit, remove, move):
            self.assertIn(address, offers)
        self.assertNotIn("set--conversation_intent", offers)
        self.assertNotIn('react--message', offers)
        self.assertNotIn("@scheduler--", offers)
        self.assertNotIn("create--budget", offers)
        self.assertNotIn("read--budget", offers)
        self.assertIn("unavailable", invoke("@assistant--create--budget", amount=0))
        self.assertIn("unavailable", invoke("@assistant--read--budget"))
        self.assertIn('unavailable', invoke('@assistant--set--conversation_summary', conversation=1))
        for action in (summary, intent):
            self.assertIn("denied", invoke(action, conversation=1))
        for action, fields in [(summary, dict(summary="Private")),
                               (add, dict(section="Purpose", text="Private")),
                               (edit, dict(bullet=1, text="Private")),
                               (move, dict(bullet=1, before=0)), (remove, dict(bullet=1))]:
            self.assertIn("denied", invoke(action, conversation=1, revision=0, **fields))

        self.assertIn('coworker-invited', request('invite-coworker (name builder) (conversation 1)'))
        self.assertIn('revision', invoke(summary, conversation=1))
        self.assertIn('revision', invoke(intent, conversation=1))
        self.assertIn("invalid-input", invoke(summary, conversation=1, revision=0, summary="x", actor="dan"))
        self.assertIn("invalid-input", invoke(add, conversation=1, revision=0, section="Other", text="no"))
        self.assertIn("invalid-input", invoke(edit, conversation=1, revision=0, bullet=1))
        self.assertIn("invalid-input", invoke(edit, conversation=1, revision=0, bullet=1, section="Context", text=" "))
        self.assertIn("invalid-input", invoke(move, conversation=1, revision=0, bullet=1, before=-1))
        self.assertIn("invalid-input", invoke(intent, conversation=1, revision=0, bullets=[]))
        self.assertIn("unavailable", invoke("@builder--set--conversation_intent", conversation=1, revision=0, bullets=[]))
        self.assertIn("revision", invoke(summary, conversation=1, revision=0, summary="[Guide](guide.md)"))
        self.assertIn("stale", invoke(summary, conversation=1, revision=0, summary="late"))
        self.assertIn("Guide", invoke(summary, conversation=1))

        def read_intent(room, revision=0):
            return request(f'read-conversation-intent (conversation {room}) (revision {revision})')

        def current():
            return int(re.search(r'\(revision (\d+)\)', read_intent(1))[1])

        def change(action, **fields):
            reply = invoke(action, conversation=1, revision=current(), **fields)
            self.assertIn("revision", reply)
            return reply

        self.assertIn("unknown-bullet", invoke(edit, conversation=1, revision=0, bullet=3, text="Unknown"))
        first = change(add, section="Values", text="First")
        self.assertRegex(first, r'bullet\D+1\b')
        revision = current()
        self.assertIn('(editor "builder")', read_intent(1))
        self.assertIn("First", invoke(intent, conversation=1))
        change(add, section="Risk Tolerance", text="Keep me")
        self.assertIn("stale", invoke(remove, conversation=1, revision=revision, bullet=1))
        change(edit, bullet=1, text="Second")
        self.assertIn("Values", read_intent(1))
        change(edit, bullet=1, section="Escalation Conditions")
        change(move, bullet=2, before=1)
        parent = read_intent(1)
        self.assertIn("Escalation Conditions", parent)
        self.assertIn("Risk Tolerance", parent)
        self.assertNotIn("First", parent)
        self.assertLess(parent.index("Keep me"), parent.index("Second"))
        change(move, bullet=2, before=0)
        parent = read_intent(1)
        self.assertLess(parent.index("Second"), parent.index("Keep me"))
        previous = current()
        for anchor, error in [(1, "invalid-position"), (99, "unknown-bullet")]:
            self.assertIn(error, invoke(move, conversation=1, revision=previous, bullet=1, before=anchor))
        self.assertEqual(previous, current())
        change(remove, bullet=2)
        self.assertNotIn("Keep me", read_intent(1))
        self.assertIn("First", read_intent(1, revision))
        self.assertIn('(editor "builder")', request('read-conversation-metadata (conversation 1)'))
        self.assertIn('(revision 0)', read_intent(branch))
        self.assertIn('(revision 0)', request(f'read-conversation-metadata (conversation {branch})'))

        # A branch-only reader must not receive the parent's text in a tool result.
        self.assertIn('coworker-created', request('duplicate-coworker (from assistant) (name reviewer)'))
        self.assertIn('coworker-invited', request(f'invite-coworker (name reviewer) (conversation {branch})'))
        for action in (summary, intent):
            answer = invoke(action, conversation=1)
            self.assertIn("denied", answer)
            self.assertNotIn("Guide", answer)
            self.assertNotIn("Second", answer)
        # The editor still participates in the parent. No stored text comes back on write.
        self.assertIn("revision", invoke(summary, conversation=1, revision=1, summary=""))
        self.assertIn('(summary "")', request('read-conversation-metadata (conversation 1)'))
        removed = change(remove, bullet=1)
        self.assertNotIn("Second", removed)
        self.assertNotIn("Second", read_intent(1))
        self.assertRegex(change(add, section="Context", text="New"), r'bullet\D+3\b')
        self.assertIn("First", read_intent(1, revision))


if __name__ == "__main__":
    unittest.main()
