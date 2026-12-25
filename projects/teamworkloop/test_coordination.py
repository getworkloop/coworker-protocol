"""Verify admission and recovery against a disposable CWR store."""
from pathlib import Path
import tempfile
import unittest

from test_coworkers import store_session


class Coordination(unittest.TestCase):
    def test_replay_after_restart(self):
        with tempfile.TemporaryDirectory() as tmp:
            db = Path(tmp) / "test.sqlite"

            def store(*requests):
                with store_session(db, "coordinate-assistant") as call:
                    return [call(*row) for row in requests]

            _, jobs, branch = store(
                ["ask", "dan", "origin", "@assistant coordinate", 1, 1],
                ["jobs", "worker"], ["create", "dan", "branch", "Investigation", 1, 0])
            key = jobs[1][0]
            target = branch[1]
            grants = [["allow", "assistant", 1, op] for op in ("send", "invoke")]
            fields = ["send", target, "check", "@assistant status", 0, "assistant"]
            ask = ["coordinate", key, fields, grants, 1, 2, 1]
            deny = ["coordinate", key, fields, grants[:1], 1, 2, 1]
            note = ["coordinate", key, ["send", target, "note", "FYI", 0, "-"],
                    grants[:1], 1, 2, 1]
            denied, sent, retry, pending = store(deny, note, note, ask)
            self.assertEqual(denied, ["coordinate", "denied"])
            self.assertEqual(sent[1], "sent")
            self.assertEqual(retry, sent[:3])
            self.assertEqual(pending[1], "pending")
            replay, recovered = store(ask, ["jobs", "worker"])
            self.assertEqual(replay, pending[:3])
            self.assertEqual(len(recovered), 3)
            child = recovered[2]
            self.assertEqual(child[2:5], ["assistant", target, pending[2]])
            _, answer = store(["reply", child[0], "Ready", 3], ask)
            self.assertEqual(answer[1:3], ["answered", pending[2]])
            self.assertEqual(answer[-2:], ["assistant", "Ready"])
            retry, revoked, _, stale = store(ask, deny, ["reply", key, "Reported", 4], ask)
            self.assertEqual(retry, answer)
            self.assertEqual(revoked, denied)
            self.assertEqual(stale, denied)

    def test_concurrent_invite(self):
        with tempfile.TemporaryDirectory() as tmp:
            db = Path(tmp) / "shared.sqlite"
            with store_session(db, "coordinate-assistant") as worker:
                worker("ask", "dan", "origin", "@assistant coordinate", 1, 1)
                key = worker("jobs", "worker")[1][0]
                target = worker("create", "dan", "branch", "Review", 1, 0)[1]
                with store_session(db, "coordinate-assistant") as other:
                    self.assertEqual(other("duplicate-coworker", "dan", "copy",
                                           "reviewer", "assistant")[1], "coworker-created")
                    self.assertEqual(other("invite-coworker", "dan", "invite",
                                           "reviewer", target)[1], "coworker-invited")
                note = ["send", target, "note", "FYI", 0, "-"]
                for _ in range(2):
                    self.assertEqual(worker("coordinate", key, note,
                                            [["allow", "assistant", 1, "send"]], 1, 2, 1),
                                     ["coordinate", "denied"])
