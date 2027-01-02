"""A pending turn may read only the levels shared with its whole audience."""
from pathlib import Path
import tempfile
import unittest

from test_coworkers import store_session


class ReadIntent(unittest.TestCase):
    def test_access(self):
        with tempfile.TemporaryDirectory() as tmp, store_session(Path(tmp) / "room.sqlite") as call:
            child = call("create", "dan", "branch", "Review", 1, 0)[1]
            call("conversation-intent", "dan", "save", ["save", [0, "Purpose", "Private"]], 1, 0)
            call("duplicate-coworker", "dan", "copy", "reviewer", "assistant")
            call("invite-coworker", "dan", "invite", "reviewer", child)
            for actor in ("reviewer", "assistant"):
                call("ask", "dan", actor, "@" + actor + " review", child, 1, [], actor)
                job = call("jobs")[1][0]

                def read(**args):
                    return call("discover", job, "cwr_read_intent", list(args.items()), child)[1]

                self.assertEqual(dict(dict(read())["results"][0])["conversation_id"], child)
                self.assertIsNone(read(ancestors="all"))
                self.assertIsNone(read(ancestors=1))
                self.assertIsNone(read(conversation_id=1))
                self.assertIsNone(read(ancestors=-1))
                call("reply", job, "Done", 2)
                self.assertIsNone(read())
