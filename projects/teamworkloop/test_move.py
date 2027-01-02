"""Exercise move authorization, nested intent and durable history without a network."""
from pathlib import Path
import tempfile
import unittest

from test_coworkers import store_session


class Move(unittest.TestCase):
    def test_move(self):
        with tempfile.TemporaryDirectory() as tmp:
            db = Path(tmp) / "move.sqlite"
            with store_session(db, "coordinate-assistant") as call:
                old = call("create", "dan", "old", "Old", 1, 0)[1]
                new = call("create", "dan", "new", "New", 1, 0)[1]
                call("send", "dan", "origin", "Starting point", old, 1)
                branch = call("create", "dan", "branch", "Topic", old, -1)[1]
                child = call("create", "dan", "child", "Work", branch, 0)[1]
                grant = [["allow", "dan", old, "move"], ["allow", "dan", new, "move"]]
                read = [0, 0, 0, ""]
                def govern(n, plan, rules=grant):
                    return call("govern", "dan", "key", plan, n, rules, "1798761600000")[1:]

                def preview(rules=grant):
                    return govern(branch, [old, new, 0, ""], rules)

                self.assertEqual(preview(grant[:1]), [])
                self.assertEqual(preview(grant[1:]), [])
                self.assertEqual(preview(grant + [["deny", "dan", child, "move"]]), [])
                self.assertEqual(govern(branch, [old, child, 0, ""]), [])
                self.assertEqual([x[1] for x in govern(child, read)[1]][-3:], ["Old", "Topic", "Work"])
                stale = preview()[0]
                call("conversation-intent", "dan", "save",
                     ["save", [0, "Constraints", "Check first"]], new, 0)
                self.assertEqual(govern(branch, [old, new, stale, "stale"]), [])
                call("ask", "dan", "pending", "@assistant wait", child, 3)
                job = call("jobs", "worker")[1][0]
                def read_all(job):
                    page = call("discover", job, "cwr_read_intent", [["ancestors", "all"]], child)[1]
                    return [dict(row)["conversation_id"] for row in dict(page)["results"]]

                self.assertEqual(read_all(job), [1, old, branch, child])
                self.assertEqual(preview(), [])
                call("reply", job, "Done", 4)
                checkpoint, before, after, _ = preview()
                self.assertEqual(before[-2][0], old)
                self.assertEqual(after[-2][3][0][2], "Check first")
                self.assertEqual(govern(branch, [old, new, checkpoint, "New owner"])[2:4], [new, 0])
                call("ask", "dan", "after", "@assistant check", child, 5)
                job = call("jobs", "worker")[1][0]
                self.assertEqual(read_all(job), [1, new, branch, child])
                self.assertEqual(read_all(job), [1, new, branch, child])
                call("reply", job, "Done", 5)
                call("ask", "dan", "parent", "@assistant branch", old, 5)
                parent = call("jobs", "worker")[1]
                def create_again():
                    fields = ["branch", old, "retry", "Review", parent[4], "-"]
                    return call("coordinate", parent[0], fields,
                                [["allow", "assistant", old, "branch"]], old, 6, 1)[1:]
                created = create_again()
                self.assertEqual(created[0], "branch")
                topic = created[1]
                token = govern(topic, [old, new, 0, ""])[0]
                self.assertEqual(govern(topic, [old, new, token, "Review"])[2], new)
                self.assertEqual(create_again(), ["branch", topic])
                call("reply", parent[0], "Done", 7)
                self.assertEqual(call("duplicate-coworker", "dan", "copy", "reviewer",
                                      "assistant")[1], "coworker-created")
                self.assertEqual(call("invite-coworker", "dan", "invite", "reviewer",
                                      1)[1], "coworker-invited")
                self.assertEqual(call("create", "dan", "branch", "Topic", old, -1)[1], branch)
            with store_session(db, "coordinate-assistant") as call:
                self.assertEqual([x[1] for x in govern(child, read)[1]][-3:], ["New", "Topic", "Work"])
                event = govern(branch, read)[3][0]
                self.assertEqual(event[:3], [branch, old, new])
                self.assertGreater(event[3], 0)
                self.assertEqual(event[-1], "New owner")
