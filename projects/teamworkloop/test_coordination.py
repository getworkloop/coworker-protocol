"""Exercise the real host, workers, TLS and graph with a scripted provider."""
import os
import re
from pathlib import Path
import shlex
import sqlite3
import tempfile
import time
import unittest
from unittest.mock import patch

from store_wire import data
from test_coworkers import APP, running, store_session
from test_rbel_protocol import graph


class Coordination(unittest.TestCase):
    def test_round_trip(self):
        with tempfile.TemporaryDirectory() as tmp, patch.dict(
                os.environ, TEAMWORKLOOP_UUID_REFS="0", PATH=tmp + os.pathsep + os.environ["PATH"]):
            root = Path(tmp)
            folder = root / "room"
            fake = root / "codex"
            fake.write_text("#!/bin/sh\nexec deno run -A " +
                            shlex.quote(str(APP / "fake_codex.ts")) + ' "$@" --coordination\n')
            fake.chmod(0o700)
            with running(folder) as port, graph(folder, port) as (send, receive):
                def request(key, body):
                    send(f'(request "{key}" ({body}))')
                    return receive()

                channel = request("new", 'create-channel (name "#coworkers")')
                parent = int(re.search(r"\d+", channel)[0])
                self.assertIn("coworker-created", request(
                    "copy", "duplicate-coworker (from assistant) (name reviewer)"))
                self.assertIn("coworker-invited", request(
                    "invite", f"invite-coworker (name reviewer) (conversation {parent})"))

                def grant(*operations):
                    rows = data([["allow", "assistant", parent, op] for op in operations])
                    (folder / "coordination.rbel.md").write_text(
                        f"# Coordination\n\n```rbel code=grants\n'{rows}\n```\n")

                self.assertTrue((folder / "coordination.rbel.md").is_file())
                self.assertIn('(author "dan")', request("go",
                    f'send-message (conversation {parent}) (text "@assistant coordinate")'))
                events = [receive() for _ in range(20)]
                self.assertEqual(sum("FYI @assistant" in row for row in events), 1)
                # Each directory row starts with the conversation ID, title and parent ID.
                branches = {}
                for row in events:
                    if row.startswith("(conversation "):
                        child, origin = re.findall(r'\(number "(\d+)"\)', row)[:2]
                        branches[int(child)] = int(origin)
                direct = {child for child, origin in branches.items() if origin == parent}
                self.assertEqual(len(direct), 5)
                nested, = set(branches) - direct
                self.assertIn(branches[nested], direct)
                review, = [row for row in events if '(author "reviewer")' in row]
                self.assertIn(f'(conversation {nested})', review)
                self.assertIn("Reviewer found a blocker" + " / Reviewed the launch." * 4, events[-1])
                self.assertIn('(author "assistant")', events[-1])
                self.assertIn(f'(conversation {parent})', events[-1])

                # Exercise the generated default policy before replacing it.
                request("organize",
                    f'send-message (conversation {parent}) (text "@assistant organize {nested}")')
                for state in ("open", "archived", "open"):
                    event = receive()
                    self.assertTrue(event.startswith("(conversation "), event)
                    self.assertIn("Launch review", event)
                    self.assertIn(state, event)
                self.assertIn("Organized", receive())

                def wait_for_marker(name):
                    for _ in range(600):
                        if (root / name).exists():
                            return (root / name).read_text()
                        time.sleep(0.05)
                    self.fail(f"Missing {name}")

                request("delegate",
                    f'send-message (conversation {parent}) (text "@assistant delegate {nested}")')
                self.assertIn("@reviewer hold", receive())
                source = int(re.search(r"Delegated (\d+)", receive())[1])
                turn = wait_for_marker("holding")
                request("withdraw",
                    f'send-message (conversation {parent}) (text "@assistant withdraw {nested} {source}")')
                self.assertIn("Stopped", receive())
                self.assertEqual(wait_for_marker("interrupt"), turn)

                # The request is durable before Reviewer can answer. Revoke
                # invocation while the parent is waiting for that response.
                self.assertIn('(author "dan")', request("hold",
                    f'send-message (conversation {parent}) (text "@assistant check {nested}")'))
                self.assertIn("@reviewer wait", receive())
                grant("send", "branch", "include")
                (root / "release").touch()
                self.assertIn('(author "reviewer")', receive())
                self.assertIn("Reply withheld", receive())

                # A new turn in the nested branch also sees withdrawal at the root.
                grant("branch")
                self.assertIn('(author "dan")', request("again",
                    f'send-message (conversation {nested}) (text "@assistant revoked")'))
                self.assertIn("Grant withdrawn", receive())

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

    def test_participant_stops_delegation_tree(self):
        with tempfile.TemporaryDirectory() as tmp:
            db = Path(tmp) / "tree.sqlite"
            grants = [["allow", "assistant", 1, op] for op in ("send", "invoke")]
            with store_session(db, "coordinate-assistant") as call:
                call("ask", "dan", "origin", "@assistant coordinate", 1, 1)
                parent = call("jobs", "worker")[1]
                child = call("create", "dan", "branch", "Review", 1, 0)[1]
                fields = ["start", child, "review", "@assistant check", 0, "assistant"]
                source = call("coordinate", parent[0], fields, grants, 1, 2, 1)[2]
                call("ask", "dan", "other", "@assistant unrelated", child, 3)
                stop = dict(member="randall", conversation=1, message=parent[4], receipt="cancel")
                self.assertEqual(call("stop", dict(stop, conversation=child))[1:], ["denied"])
                self.assertEqual(call("stop-at", dict(stop, time=1798000000123))[1:],
                                 ["stopped", [child, source]])
                self.assertEqual(len(call("jobs")), 2)
                with sqlite3.connect(db) as log:
                    entries = [row[0] for row in log.execute(
                        "SELECT entry FROM log WHERE entry LIKE '%stopped_at_ms%'")]
                    self.assertTrue(entries)
                    self.assertIn("1798000000123", str(entries))
            with store_session(db, "coordinate-assistant") as call:
                self.assertEqual(call("stop", stop)[1:], ["replay"])
                self.assertEqual(len(call("jobs")), 2)
                self.assertEqual(call("stop", dict(stop, member="dan"))[1:], ["denied"])

    def test_cascade_respects_revoked_branch_grant(self):
        grants = [["allow", "assistant", 1, op] for op in ("send", "invoke")]
        with tempfile.TemporaryDirectory() as tmp, store_session(
                Path(tmp) / "room.sqlite", "coordinate-assistant") as call:
            call("ask", "dan", "parent", "@assistant coordinate", 1, 1)
            parent = call("jobs", "worker")[1]
            branch = call("create", "dan", "branch", "Plan", 1, 0)[1]
            nested = call("create", "dan", "nested", "Review", branch, 0)[1]
            call("ask", "dan", "plan", "@assistant plan", branch, 2)
            plan = call("jobs", "worker")[-1]
            fields = ["start", nested, "review", "@assistant check", 0, "assistant"]
            source = call("coordinate", plan[0], fields, grants, branch, 3, 1)[2]
            grants.append(["deny", "assistant", nested, "invoke"])
            stop = ["stop", branch, "halt", "-", plan[4], "-"]
            self.assertEqual(call("coordinate", parent[0], stop, grants, 1, 4, 1)[1:],
                             ["stopped", plan[4]])
            self.assertEqual([job[4] for job in call("jobs", "worker")[1:]], [parent[4], source])

    def test_stop_queued(self):
        with tempfile.TemporaryDirectory() as tmp:
            db = Path(tmp) / "test.sqlite"
            grants = [["allow", "assistant", 1, op] for op in ("send", "invoke")]
            with store_session(db, "coordinate-assistant") as call:
                call("ask", "dan", "origin", "@assistant coordinate", 1, 1)
                key = call("jobs", "worker")[1][0]
                target = call("create", "dan", "branch", "Review", 1, 0)[1]
                def start(receipt):
                    fields = ["start", target, receipt, "@assistant check", 0, "assistant"]
                    return call("coordinate", key, fields, grants, 1, 2, 1)[2]

                source = start("first")
                sibling = start("second")
                call("ask", "dan", "own", "@assistant hello", target, 3)
                other = call("jobs", "worker")[-1][4]

                def stop(call, message, rules=grants, receipt="cancel"):
                    fields = ["stop", target, receipt, "-", message, "-"]
                    return call("coordinate", key, fields, rules, 1, 4, 1)[1]

                self.assertEqual(stop(call, other, receipt="participant"), "stopped")
                self.assertEqual(stop(call, source, grants[:1]), "denied")
                self.assertEqual(stop(call, source), "stopped")
                self.assertEqual(stop(call, sibling), "denied")
            with store_session(db, "coordinate-assistant") as call:
                self.assertEqual(stop(call, source), "replay")
                self.assertEqual([job[4] for job in call("jobs", "worker")[2:]],
                                 [sibling])
                call("reply", call("jobs", "worker")[2][0], "Done", 5)
                self.assertEqual(stop(call, sibling, receipt="late"), "denied")

    def test_default_tree_scope(self):
        with tempfile.TemporaryDirectory() as tmp:
            db = Path(tmp) / "test.sqlite"
            with store_session(db, "coordinate-assistant") as call:
                call("ask", "dan", "origin", "@assistant coordinate", 1, 1)
                key = call("jobs", "worker")[1][0]
                other = call("create-channel", "dan", "other", "#other", 0, 0)[1]
                child = call("create", "dan", "child", "Child", 1, 0)[1]
                rules = [["allow", "assistant", "tree", "send"]]

                def permissions(target):
                    fields = ["permissions", target, "-", "-", 0, "-"]
                    return call("coordinate", key, fields, rules, 1, 2, 1)

                self.assertEqual(permissions(other), ["coordinate", "permissions", []])
                self.assertEqual(permissions(child), ["coordinate", "permissions", ["send"]])

                def post(target):
                    fields = ["send", target, str(target), "FYI", 0, "-"]
                    return call("coordinate", key, fields, rules, 1, 2, 1)[1]
                self.assertEqual(post(other), "denied")
                self.assertEqual(post(child), "sent")

    def test_archive_discovery_and_permissions(self):
        with tempfile.TemporaryDirectory() as tmp:
            with store_session(Path(tmp) / "test.sqlite", "coordinate-assistant") as call:
                child = call("create", "dan", "child", "Child", 1, 0)[1]
                call("send", "dan", "seed", "evidence", child, 1)
                call("ask", "dan", "origin", "@assistant check branches", 1, 2)
                key = call("jobs", "worker")[1][0]
                rules = [["allow", "assistant", "tree", "send"]]

                def discover(tool, **args):
                    return dict(call("discover", key, "cwr_" + tool,
                                     [[k, v] for k, v in args.items()], 1)[1])

                def check(state):
                    parent = discover("navigate_conversation")
                    self.assertEqual(dict(parent["conversation"])["state"], "open")
                    branch = discover("navigate_conversation", conversation_id=child)
                    self.assertEqual(dict(branch["conversation"])["state"], state)
                    for page in (parent, discover("list_conversations"),
                                 discover("search_conversations", query="evidence"),
                                 discover("browse_conversation", conversation_id=child)):
                        rows = [dict(row) for row in page["results"]]
                        self.assertEqual([row["state"] for row in rows
                                          if row["conversation_id"] == child], [state])
                    fields = ["permissions", child, "-", "-", 0, "-"]
                    expected = ["permissions", ["send"]] if state == "open" else ["denied"]
                    self.assertEqual(call("coordinate", key, fields, rules, 1, 3, 1)[1:], expected)

                check("open")
                call("archive", "dan", "close", "", child)
                check("archived")
                call("restore", "dan", "reopen", "", child)
                check("open")

    def test_discovery_with_no_fields(self):
        with tempfile.TemporaryDirectory() as tmp:
            with store_session(Path(tmp) / "test.sqlite", "coordinate-assistant") as call:
                call("send", "dan", "seed", "evidence", 1, 1)
                call("ask", "dan", "origin", "@assistant list conversations", 1, 2)
                key = call("jobs", "worker")[1][0]
                listing = call("discover", key, "cwr_list_conversations", [], 1)
                self.assertEqual(dict(dict(listing[1])["results"][0])["conversation_id"], 1)
                browse = call("discover", key, "cwr_browse_conversation", [["conversation_id", 1]], 1)
                post = dict(dict(browse[1])["results"][0])
                self.assertEqual((post["author"], post["text"]), ("dan", "evidence"))
                page = call("discover", key, "cwr_search_conversations", [["query", "missing"]], 1)
                self.assertEqual(dict(page[1]), {"results": [], "next": None})
                call("reply", key, "Done", 2)
                self.assertEqual(call("discover", key, "cwr_list_conversations", [], 1),
                                 ["discover", None])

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

    def test_branch_edits(self):
        with tempfile.TemporaryDirectory() as tmp:
            db = Path(tmp) / "test.sqlite"
            grants = [["allow", "assistant", 1, op] for op in ("rename", "archive", "restore")]

            def edit(op, request="one", title="-", rules=grants, target=None):
                fields = [op, child if target is None else target, request, title, 0, "-"]
                return call("coordinate", job, fields, rules, 1, 4, 1)[1:]

            def check(state):
                def discover(tool, args):
                    return dict(call("discover", job, "cwr_" + tool, args, 1)[1])
                rows = discover("navigate_conversation", [])["results"]
                self.assertIn((child, "Next", state), [
                    tuple(dict(r)[k] for k in ("conversation_id", "title", "state")) for r in rows])
                args = [["conversation_id", child]]
                origin = dict(discover("navigate_conversation", args)["conversation"])
                self.assertEqual((origin["parent_conversation_id"], origin["source_message_id"]), (1, source))
                history = discover("browse_conversation", args)["results"]
                self.assertEqual(dict(history[0])["text"], "evidence")

            with store_session(db, "coordinate-assistant") as call:
                call("ask", "dan", "origin", "@assistant organize", 1, 1)
                job, _, _, _, source, *_ = call("jobs", "worker")[1]
                call("reply", job, "Starting", 2)
                child = call("create", "dan", "child", "Child", 1, source)[1]
                call("send", "dan", "note", "evidence", child, 2)
                call("ask", "dan", "manage", "@assistant organize", 1, 3)
                job = call("jobs", "worker")[1][0]
                self.assertEqual(edit("archive", target=1), ["denied"])
                self.assertEqual(edit("archive", rules=[["allow", "assistant", 1, "branch"]]), ["denied"])
                deny = grants + [["deny", "assistant", child, "archive"]]
                self.assertEqual(edit("archive", rules=deny), ["denied"])
                self.assertEqual(edit("permissions"), ["permissions", ["rename", "archive"]])
                self.assertEqual(edit("rename", title="Next")[:2], ["renamed", child])
                self.assertEqual(edit("rename", title="Conflict"), ["denied"])
                call("ask", "dan", "busy", "@assistant working", child, 3)
                self.assertEqual(edit("archive"), ["denied"])
                self.assertEqual(edit("permissions"), ["permissions", ["rename"]])
                call("reply", call("jobs", "worker")[2][0], "Done", 4)
                self.assertEqual(edit("archive")[:2], ["archived", child])
                self.assertEqual(edit("permissions"), ["permissions", ["restore"]])
                self.assertEqual(edit("restore", rules=grants[:2]), ["denied"])
                check("archived")
            with store_session(db, "coordinate-assistant") as call:
                self.assertEqual(edit("archive", rules=deny), ["denied"])
                self.assertEqual(edit("restore")[:2], ["restored", child])
                self.assertEqual(edit("archive"), ["archived", child])
                self.assertEqual(edit("restore"), ["restored", child])
                self.assertEqual(edit("rename", title="Next"), ["renamed", child])
                check("open")

    def test_branch_scope(self):
        with tempfile.TemporaryDirectory() as tmp:
            with store_session(Path(tmp) / "test.sqlite", "coordinate-assistant") as call:
                parent = call("create", "dan", "parent", "Parent", 1, 0)[1]
                sibling = call("create", "dan", "sibling", "Sibling", 1, 0)[1]
                child = call("create", "dan", "child", "Child", parent, 0)[1]
                call("ask", "dan", "origin", "@assistant organize", parent, 1)
                job = call("jobs", "worker")[1][0]

                def rename(target, scope=1):
                    return call("coordinate", job, ["rename", target, "edit", "Next", 0, "-"],
                                [["allow", "assistant", scope, "rename"]], parent, 2, 1)[1]

                for target in (1, parent, sibling):
                    self.assertEqual(rename(target), "denied")
                self.assertEqual(rename(child, child), "denied")
                self.assertEqual(rename(child), "renamed")
                self.assertEqual(rename(sibling), "denied")
                call("duplicate-coworker", "dan", "copy", "reviewer", "assistant")
                call("invite-coworker", "dan", "invite", "reviewer", child)
                self.assertEqual(rename(child), "denied")
