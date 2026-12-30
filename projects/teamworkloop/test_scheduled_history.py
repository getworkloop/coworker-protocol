"""Check the same branch reply from the same parent across delivery."""
from pathlib import Path
import tempfile
import unittest

from test_coworkers import store_session


class ScheduledHistory(unittest.TestCase):
    def test_branch_reply(self):
        with tempfile.TemporaryDirectory() as tmp, store_session(Path(tmp) / "room.sqlite") as call:
            child = call("create", "dan", "branch", "Review", 1, 0)[1]
            call("ask", "dan", "check", "@assistant review", child, 1)
            call("reply", call("jobs")[-1][0], "Review complete", 2)

            def browse(label, now, scheduled=False):
                if scheduled:
                    call("wake", now)
                else:
                    call("ask", "dan", label, "@assistant read review", 1, now)
                job = call("jobs")[-1]
                self.assertEqual(job[2], "scheduler" if scheduled else "dan")
                if scheduled:
                    self.assertTrue(call("start-scheduled", job[0])[1])
                page = call("discover", job[0], "cwr_browse_conversation",
                            [["conversation_id", child]], 1)[1]
                call("reply", job[0], "Done", now)
                if page is not None:
                    return [dict(row)["text"] for row in dict(page)["results"]]

            call("schedule", "dan", "timer", "read review", 1, 10, 3)
            expected = ["@assistant review", "Review complete"]
            self.assertEqual(browse("before", 4), expected)
            self.assertEqual([browse("timer", 10, True), browse("after", 11)],
                             [expected, expected])

            # Adding a real reader to the parent must still hide the branch.
            self.assertEqual(call("duplicate-coworker", "dan", "copy", "reviewer",
                                  "assistant")[1], "coworker-created")
            self.assertEqual(call("invite-coworker", "dan", "invite", "reviewer",
                                  1)[1], "coworker-invited")
            self.assertIsNone(browse("restricted", 12))
            call("schedule", "dan", "second", "read review", 1, 20, 13)
            self.assertIsNone(browse("second", 20, True))

    def test_direct_delegation_after_delivery(self):
        with tempfile.TemporaryDirectory() as tmp, store_session(
                Path(tmp) / "room.sqlite", "coordinate-assistant") as call:
            child = call("create", "dan", "branch", "Review", 1, 0)[1]
            rules = [["allow", "assistant", "tree", op] for op in ("send", "invoke", "branch")]

            def coordinate(job, fields, now):
                return call("coordinate", job[0], fields, rules, job[3], now, 1)[1:]

            def ask(key, now):
                call("ask", "dan", key, "@assistant coordinate", 1, now)
                return call("jobs", "worker")[-1]

            check = ["permissions", child, "-", "-", 0, "-"]
            delegate = ["send", child, "review", "@assistant review", 0, "assistant"]
            before = ask("before", 1)
            expected = ["permissions", ["send", "invoke", "branch"]]
            self.assertEqual(coordinate(before, check, 1), expected)
            call("reply", before[0], "Ready", 2)

            call("schedule", "dan", "timer", "read review", 1, 10, 3)
            call("wake", 10)
            scheduled = call("jobs", "worker")[-1]
            self.assertTrue(call("start-scheduled", scheduled[0])[1])
            self.assertEqual(coordinate(scheduled, delegate, 10), ["denied"])
            call("reply", scheduled[0], "Done", 10)

            after = ask("after", 11)
            self.assertEqual(coordinate(after, check, 11), expected)
            # A pre-delivery source remains visible to every reader.
            branch = ["branch", 1, "next", "Next", before[4], "-"]
            self.assertEqual(coordinate(after, branch, 12)[0], "branch")
            self.assertEqual(coordinate(after, delegate, 12)[0], "pending")
            work = call("jobs", "worker")[-1]
            call("reply", work[0], "Reviewed", 13)
            self.assertEqual(coordinate(after, delegate, 13)[-1], "Reviewed")

            # Delivery in the child must not hide a previously committed answer.
            call("schedule", "dan", "child-timer", "read review", child, 20, 14)
            call("wake", 20)
            timer = call("jobs", "worker")[-1]
            self.assertEqual(timer[2:4], ["scheduler", child])
            self.assertTrue(call("start-scheduled", timer[0])[1])
            call("reply", timer[0], "Done", 21)
            self.assertEqual(coordinate(after, delegate, 21)[-1], "Reviewed")

            self.assertEqual(call("duplicate-coworker", "dan", "copy", "reviewer",
                                  "assistant")[1], "coworker-created")
            self.assertEqual(call("invite-coworker", "dan", "invite", "reviewer",
                                  1)[1], "coworker-invited")
            self.assertEqual(coordinate(after, check, 22), ["denied"])
            self.assertEqual(coordinate(after, delegate, 22), ["denied"])

    def test_scheduled_standup(self):
        with tempfile.TemporaryDirectory() as tmp, store_session(
                Path(tmp) / "room.sqlite", "coordinate-assistant") as call:
            old = call("create", "dan", "old", "Yesterday", 1, 0)[1]
            nested = call("create", "dan", "nested", "Notes", old, 0)[1]
            call("schedule", "dan", "daily", "rotate standup", 1, 10, 1)
            call("wake", 10)
            job, _, caller, room, source, *_ = call("jobs", "worker")[-1]
            self.assertEqual((caller, room), ("scheduler", 1))
            grants = [["allow", "assistant", "tree", op] for op in
                      ("branch", "archive", "send", "invoke", "include", "rename", "restore")]

            def coordinate(op, target, message=0, rules=grants, request=None):
                fields = [op, target, request or op, "Today", message, "-"]
                return call("coordinate", job, fields, rules, room, 11, 1)[1:]

            self.assertEqual(coordinate("branch", room, source), ["denied"])
            self.assertTrue(call("start-scheduled", job)[1])
            self.assertEqual(coordinate("permissions", room), ["permissions", ["branch"]])
            self.assertEqual(coordinate("permissions", old), ["permissions", ["archive"]])
            self.assertEqual(coordinate("branch", room, source, []), ["denied"])
            self.assertEqual(coordinate("archive", room), ["denied"])
            self.assertEqual(coordinate("archive", nested), ["denied"])
            deny = grants + [["deny", "assistant", old, "archive"]]
            self.assertEqual(coordinate("archive", old, rules=deny), ["denied"])
            created = coordinate("branch", room, source)
            self.assertEqual(created[0], "branch")
            self.assertEqual(coordinate("branch", room, source), created[:2])
            call("ask", "dan", "busy", "@assistant finish", old, 11)
            busy = call("jobs", "worker")[-1]
            self.assertEqual(coordinate("branch", room, busy[4], request="wrong-source"), ["denied"])
            for op in ("archive", "rename", "send", "start", "stop", "branch"):
                with self.subTest(op=op):
                    self.assertEqual(coordinate(op, old, busy[4], request="busy-" + op), ["denied"])
            call("reply", busy[0], "Finished", 12)
            self.assertEqual(coordinate("archive", old)[:2], ["archived", old])
            self.assertEqual(coordinate("restore", old), ["denied"])
            call("duplicate-coworker", "dan", "copy", "reviewer", "assistant")
            call("invite-coworker", "dan", "invite", "reviewer", 1)
            self.assertEqual(coordinate("archive", created[1], request="mismatch"), ["denied"])
