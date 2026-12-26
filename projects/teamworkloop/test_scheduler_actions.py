"""Scheduler actions use the active member's authority and room."""
from pathlib import Path
import tempfile
import unittest

from test_coworkers import store_session


class SchedulerActions(unittest.TestCase):
    def test_scope_and_replay(self):
        with tempfile.TemporaryDirectory() as tmp, store_session(Path(tmp) / "test.sqlite") as store:
            def ask(name, key, room=1):
                store("ask", name, key, "@assistant check later", room, 10)
                return store("jobs")[-1]

            def action(job, verb, **fields):
                _, _, _, room, source = job
                address = "@scheduler--" + verb if verb else None
                return store("worker-action", "assistant", source,
                             [source, 1, address, fields], room, False, 10)[1:]

            job = ask("dan", "first")
            offers = {dict(row)["address"]: dict(row)["input"] for row in action(job, None)[1]}
            fields = dict(offers["@scheduler--create--schedule"])
            self.assertEqual(dict(fields["due_ms"]), {"type": "integer", "required": True})
            self.assertEqual(dict(fields["instruction"]), {"type": "string", "required": True})
            self.assertEqual(dict(fields["interval_ms"]), {"type": "integer"})
            self.assertEqual(offers["@scheduler--list--schedules"], [])
            self.assertEqual(action(job, "create--schedule", due_ms=10, instruction="past")[0], 400)
            create = dict(due_ms=20, instruction="check")
            for extra in (dict(owner="randall"), dict(conversation=2)):
                self.assertEqual(action(job, "create--schedule", **create, **extra),
                                 [400, "invalid-input"])
            self.assertEqual(dict(action(job, "list--schedules")[1])["schedules"], [])
            status, receipt = action(job, "create--schedule", **create)
            self.assertEqual(status, 200)
            key = "chat:" + str(job[-1])
            self.assertEqual(receipt, [["id", key], ["status", "pending"], ["due_ms", 20],
                                       ["interval_ms", 0], ["instruction", "check"]])
            self.assertEqual(store("next-time")[1:], [20])
            self.assertEqual(action(job, "create--schedule", **create), [200, receipt])
            self.assertEqual(action(job, "create--schedule", due_ms=21, instruction="check")[0], 409)
            self.assertEqual(action(job, "get--schedule", id=key), [200, receipt])
            self.assertEqual(dict(action(job, "list--schedules")[1])["schedules"],
                             [[1, key, "check", 20, 0, "pending"]])
            branch = store("create", "dan", "child", "Other", 1, 0)[1]
            for other in [ask("randall", "other"), ask("dan", "branch", branch)]:
                self.assertEqual(dict(action(other, "list--schedules")[1])["schedules"], [])
                for verb in ("get--schedule", "cancel--schedule"):
                    self.assertEqual(action(other, verb, id=key)[0], 404)
            cancelled = action(job, "cancel--schedule", id=key)
            self.assertEqual(dict(cancelled[1])["status"], "cancelled")
            self.assertEqual(action(job, "cancel--schedule", id=key), cancelled)
            self.assertEqual(store("next-time")[1:], [None])
            store("reply", job[0], "done", 11)
            self.assertEqual(action(job, "get--schedule", id=key)[0], 403)
            store("schedule", "dan", "existing", "check", 1, 30, 11)
            store("wake", 30)
            scheduled = store("jobs")[-1]
            self.assertEqual(scheduled[2], "scheduler")
            self.assertFalse(any(dict(row)["address"].startswith("@scheduler--")
                                 for row in action(scheduled, None)[1]))
            self.assertEqual(action(scheduled, "create--schedule",
                                    due_ms=40, instruction="repeat")[0], 403)
