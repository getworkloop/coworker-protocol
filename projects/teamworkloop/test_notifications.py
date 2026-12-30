"""One-shot idle watches in disposable graphs."""
import json
import os
from pathlib import Path
import shlex
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from test_coworkers import APP, running, store_session
from test_rbel_protocol import graph

GRANTS = [["allow", "assistant", "tree", op] for op in ("send", "invoke")]
REVIEW = "Review the result and report back."


def action(call, job, verb, rules=GRANTS, **fields):
    address = "@notifications--" + verb if verb else None
    return call("worker-action", "assistant", job[4], [job[4], 1, address, fields],
                job[3], False, 10, rules)[1:]


class Notifications(unittest.TestCase):
    def test_restart(self):
        with tempfile.TemporaryDirectory() as tmp:
            db = Path(tmp) / "room.sqlite"
            with store_session(db, "coordinate-assistant") as call:
                call("ask", "dan", "origin", "@assistant delegate", 1, 1)
                parent = call("jobs")[1]
                branch = call("create", "dan", "branch", "Investigation", 1, 0)[1]
                fields = ["start", branch, "check", "@assistant status", 0, "assistant"]
                self.assertEqual(call("coordinate", parent[0], fields, GRANTS, 1, 2, 1)[1], "pending")
                child = call("jobs")[2]
                self.assertIn("@notifications--register--watch",
                              [dict(row)["address"] for row in action(call, parent, None)[1]])
                register = dict(conversation=branch, request_id="check", instruction=REVIEW)
                receipt = action(call, parent, "register--watch", **register)
                self.assertEqual(receipt, [200, [["request_id", "check"], ["status", "pending"]]])
                self.assertEqual(action(call, parent, "register--watch", **register), receipt)
                self.assertEqual(action(call, parent, "list--watches"),
                                 [200, [["watches", [["check", branch, REVIEW]]]]])
                call("reply", parent[0], "Delegated", 11)
                self.assertEqual(call("idle-wakes", 12, GRANTS), ["idle-wakes", 1])
            with store_session(db, "coordinate-assistant") as call:
                self.assertEqual(call("idle-wakes", 13, GRANTS), ["idle-wakes", 1])
                call("reply", child[0], "Ready", 14)
            with store_session(db, "coordinate-assistant") as call:
                self.assertEqual(len(call("idle-wakes", 15, GRANTS)), 3)
                _, wake = call("jobs")
                self.assertEqual(wake[2:4], ["scheduler", 1])
                self.assertIn(REVIEW, wake[1])
            with store_session(db, "coordinate-assistant") as call:
                self.assertEqual(call("idle-wakes", 16, GRANTS), ["idle-wakes", 0])
                self.assertEqual(call("jobs"), ["jobs", wake])
                self.assertEqual(call("start-scheduled", wake[0], GRANTS)[1:], [True])
                rules = GRANTS + [["allow", "assistant", "tree", "archive"]]
                fields = ["archive", branch, "close", "Close", 0, "-"]
                self.assertEqual(call("coordinate", wake[0], fields, rules, 1, 16, 1)[1], "denied")
                call("reply", wake[0], "Reported", 17)
                self.assertEqual(call("jobs"), ["jobs"])

    def test_host(self):
        self.run_host(False)

    def test_resume_after_idle_during_drain(self):
        self.run_host(True)

    def run_host(self, drain):
        with tempfile.TemporaryDirectory() as tmp, patch.dict(
                os.environ, TEAMWORKLOOP_UUID_REFS="1", PATH=tmp + os.pathsep + os.environ["PATH"]):
            root = Path(tmp)
            folder = root / "room"
            fake = root / "codex"
            fake.write_text("#!/bin/sh\nexec deno run -A " +
                            shlex.quote(str(APP / "fake_codex.ts")) + ' "$@"\n')
            fake.chmod(0o700)
            def control(command):
                return json.loads(subprocess.check_output(
                    ["deno", "run", "-A", APP / "status.ts", folder, command], timeout=30))

            with running(folder, "--control") as port, graph(folder, port) as (send, receive):
                send('(request "go" (send-message (conversation 1) (text "@assistant watch")))')
                self.assertIn('(author "dan")', receive())
                self.assertIn("Standup review", receive())
                self.assertIn("@assistant wait", receive())
                self.assertIn("Delegated and registered", receive())
                if drain:
                    self.assertEqual(control("drain")["state"], "draining")
                (root / "release").touch()
                child = receive()
                self.assertIn("Reviewed the launch.", child)
                self.assertNotIn("(conversation 1)", child)
                if drain:
                    self.assertEqual(control("status")["state"], "drained")
                    self.assertEqual(control("resume")["state"], "running")
                wake = receive()
                self.assertIn("(conversation 1)", wake)
                self.assertIn('(author "scheduler")', wake)
                self.assertIn(REVIEW, wake)
                self.assertNotIn("Reviewed the launch.", wake)
                report = receive()
                self.assertIn("(conversation 1)", report)
                self.assertIn('(author "assistant")', report)
                self.assertIn("Report: Reviewed the launch.", report)
                self.assertEqual((root / "calls").read_text().splitlines(), ["done"] * 3)

    def test_scope_cancel_and_already_idle(self):
        with tempfile.TemporaryDirectory() as tmp, store_session(
                Path(tmp) / "room.sqlite", "coordinate-assistant") as call:
            branch = call("create", "dan", "branch", "Review", 1, 0)[1]
            call("ask", "dan", "origin", "@assistant review", 1, 1)
            parent = call("jobs")[1]
            fields = dict(conversation=branch, request_id="check", instruction=REVIEW)

            def register(rules=GRANTS, **overrides):
                return action(call, parent, "register--watch", rules, **(fields | overrides))

            self.assertEqual(register(conversation=1)[0], 403)
            self.assertEqual(register(owner="randall")[0], 400)
            self.assertEqual(register(GRANTS[:1])[0], 403)
            self.assertEqual(register()[0], 200)
            self.assertEqual(register(instruction="Changed")[0], 409)
            for name, room in [("randall", 1), ("dan", branch)]:
                call("ask", name, "other", "@assistant list", room, 2)
                other = call("jobs")[-1]
                self.assertEqual(action(call, other, "list--watches"), [200, [["watches", []]]])
                self.assertEqual(action(call, other, "cancel--watch", request_id="check")[0], 404)
                call("reply", other[0], "Done", 3)
            for _ in range(2):
                receipt = action(call, parent, "cancel--watch", request_id="check")
                self.assertEqual(dict(receipt[1])["status"], "cancelled")
            self.assertEqual(register(), receipt)
            self.assertEqual(register(request_id="fresh")[0], 200)
            self.assertEqual(call("idle-wakes", 4, GRANTS), ["idle-wakes", 1])
            call("reply", parent[0], "Delegated", 5)
            self.assertEqual(register()[0], 403)
            self.assertEqual(len(call("idle-wakes", 6, GRANTS)), 3)
            _, wake = call("jobs")
            self.assertEqual(action(call, wake, "register--watch", **fields)[0], 403)
            self.assertEqual(call("start-scheduled", wake[0], GRANTS[:1]), ["start-scheduled"])
            self.assertEqual(call("jobs"), ["jobs"])

    def test_queue_stop_failure_and_access(self):
        with tempfile.TemporaryDirectory() as tmp, store_session(
                Path(tmp) / "room.sqlite", "coordinate-assistant") as call:
            branch = call("create", "dan", "branch", "Review", 1, 0)[1]

            def watch(key):
                call("ask", "dan", key, "@assistant review", 1, 1)
                parent = call("jobs")[-1]
                receipt = action(call, parent, "register--watch", conversation=branch,
                                 request_id=key, instruction=REVIEW)
                self.assertEqual(receipt[0], 200)
                call("reply", parent[0], "Delegated", 2)

            for key in ("failed", "stopped"):
                call("ask", "dan", key, "@assistant work", branch, 1)
            _, failed, stopped = call("jobs")
            watch("both")
            call("reply", failed[0], "Could not finish", 3, 1, [], "failed")
            self.assertEqual(call("idle-wakes", 4, GRANTS), ["idle-wakes", 1])
            call("stop", dict(member="dan", conversation=branch, message=stopped[4], receipt="stop"))
            self.assertEqual(len(call("idle-wakes", 5, GRANTS)), 3)
            _, wake = call("jobs")
            self.assertIn("stopped or failed", wake[1])
            call("reply", wake[0], "No result", 6)
            watch("revoked")
            denied = GRANTS + [["deny", "assistant", branch, "invoke"]]
            self.assertEqual(call("idle-wakes", 7, denied), ["idle-wakes", 0])
            watch("changed")
            call("duplicate-coworker", "dan", "copy", "reviewer", "assistant")
            call("invite-coworker", "dan", "invite", "reviewer", branch)
            self.assertEqual(call("idle-wakes", 8, GRANTS), ["idle-wakes", 0])
            self.assertEqual(call("jobs"), ["jobs"])
