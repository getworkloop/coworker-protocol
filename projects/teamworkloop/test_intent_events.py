"""Inspect the store projection independently of provider history."""
from pathlib import Path
import tempfile
import unittest

from test_coworkers import store_session
from test_notifications import action, GRANTS, REVIEW


class IntentEvents(unittest.TestCase):
    def test_authorized_levels(self):
        with tempfile.TemporaryDirectory() as tmp, store_session(Path(tmp) / "room.sqlite") as call:
            two = call("create", "dan", "two", "Two", 1, 0)[1]
            three = call("create", "dan", "three", "Three", two, 0)[1]
            call("duplicate-coworker", "dan", "copy", "reviewer", "assistant")
            call("invite-coworker", "dan", "invite", "reviewer", three)
            call("conversation-intent", "dan", "save", ["save", [0, "Purpose", "Private"]], two, 0)
            self.assertEqual(call("jobs"), ["jobs"])

            def positions(key, actor):
                call("ask", "dan", key, "@" + actor + " review", three, 1, [], actor)
                job = call("jobs")[1]
                context = call("undelivered", 0, job[4], "resume", three, actor)[-1]
                call("reply", job[0], "Done", 2)
                return context[-1]

            # Missing participation for reviewer, incompatible audience for assistant.
            for actor in ("reviewer", "assistant"):
                self.assertEqual(positions(actor, actor), [[three, 0, ""], []])
            call("invite-coworker", "dan", "both", "reviewer", two)
            local, parent = positions("again", "reviewer")
            self.assertEqual(local, [three, 0, ""])
            self.assertEqual(parent[0], two)
            self.assertGreater(parent[1], 0)
            self.assertNotIn("Private", str(parent))

    def test_no_wake(self):
        with tempfile.TemporaryDirectory() as tmp, store_session(
                Path(tmp) / "room.sqlite", "coordinate-assistant") as call:
            call("ask", "dan", "origin", "@assistant delegate", 1, 1)
            parent = call("jobs")[1]
            branch = call("create", "dan", "branch", "Investigation", 1, 0)[1]
            fields = ["start", branch, "check", "@assistant status", 0, "assistant"]
            self.assertEqual(call("coordinate", parent[0], fields, GRANTS, 1, 2, 1)[1], "pending")
            self.assertEqual(action(call, parent, "register--watch", conversation=branch,
                                    request_id="check", instruction=REVIEW)[0], 200)
            call("reply", parent[0], "Delegated", 11)
            jobs = call("jobs")
            for room in (1, branch):
                result = call("conversation-intent", "dan", str(room),
                              ["save", [0, "Purpose", "No wake"]], room, 0)
                self.assertEqual(result[0], "conversation-intent")
                self.assertEqual(call("idle-wakes", 12, GRANTS), ["idle-wakes", 1])
                self.assertEqual(call("jobs"), jobs)
            call("reply", jobs[1][0], "Ready", 14)
            self.assertEqual(len(call("idle-wakes", 15, GRANTS)), 3)
