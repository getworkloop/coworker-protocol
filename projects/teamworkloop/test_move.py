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
                grant = [["allow", "dan", old, "move"], ["allow", "dan", new, "move"],
                         ["allow", "assistant", old, "send"]]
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
                self.assertEqual(preview(), [])
                call("reply", job, "Done", 4)
                checkpoint, before, after, changes, _ = preview()
                self.assertEqual(changes, [[branch, ["send"], []], [child, ["send"], []]])
                self.assertEqual(after[-2][3][0][2], "Check first")
                self.assertEqual(govern(branch, [old, new, checkpoint, "New owner"])[2:4], [new, 0])
                self.assertEqual(call("create", "dan", "branch", "Topic", old, -1)[1], branch)
            with store_session(db, "coordinate-assistant") as call:
                self.assertEqual([x[1] for x in govern(child, read)[1]][-3:], ["New", "Topic", "Work"])
                event = govern(branch, read)[4][0]
                self.assertEqual(event[:3], [branch, old, new])
                self.assertGreater(event[3], 0)
                self.assertEqual(event[-1], "New owner")
