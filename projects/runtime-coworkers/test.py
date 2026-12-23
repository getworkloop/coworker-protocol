"""Each command opens a new process. All graph data lives in temporary files."""
from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
CLI = HERE.parents[1] / "coworkers/bin/cwr"


class Roster(unittest.TestCase):
    def test_independent_after_restart(self):
        host = HERE.parents[1] / "projects/rbel-log/target/debug/rbel-log"
        with tempfile.TemporaryDirectory() as folder:
            db = Path(folder) / "graph.sqlite"
            document = Path(folder) / "independence.rbel.md"
            source = (HERE / document.name).read_text()
            for definition in [source, source.replace('(instructions "Implement")',
                                                       '(instructions "New pack default")')
                                             .replace('(model "A")', '(model "Changed")')
                                             .replace('(model "B")', '(model "Changed")')]:
                document.write_text(definition)
                result = subprocess.run([host, db, document], cwd=HERE.parents[1],
                                        text=True, capture_output=True)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(result.stdout.strip(), "independent")

    def test_included_pack(self):
        self.check_fixture("included.rbel.md", "included")

    def test_office(self):
        self.check_fixture("office.rbel.md", "scheduled")

    def test_provider_replies(self):
        self.check_fixture("provider.rbel.md", "replied")

    def check_fixture(self, document, expected):
        host = HERE.parents[1] / "projects/rbel-log/target/debug/rbel-log"
        result = subprocess.run([host, ":memory:", HERE / document],
                                cwd=HERE.parents[1], text=True, capture_output=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout.strip(), expected)

    def test_response_session(self):
        host = HERE.parents[1] / "projects/rbel-log/target/debug/rbel-log"
        with tempfile.TemporaryDirectory() as folder:
            db = Path(folder) / "session.sqlite"
            for expected in ("pending", "replied"):
                result = subprocess.run([host, db, HERE / "session.rbel.md"],
                                        cwd=HERE.parents[1], text=True, capture_output=True)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(result.stdout.strip(), expected)

    def test_create_after_message(self):
        for actor in ("person", "assistant", "clock"):
            with self.subTest(actor=actor), tempfile.TemporaryDirectory() as folder:
                db = Path(folder) / "graph.sqlite"

                project = (HERE / "cwr.rbel.md").read_text()
                (db.parent / "cwr.rbel.md").write_text(
                    project.replace("project/caller 'person", f"project/caller '{actor}"))

                def command(*args, fail=False):
                    result = subprocess.run([CLI, "--graph", db, "graph", *args],
                                            cwd=db.parent, text=True, capture_output=True)
                    self.assertEqual(result.returncode == 0, not fail, result.stderr)
                    return (result.stderr if fail else result.stdout).strip()

                def log():
                    with sqlite3.connect(db) as connection:
                        return connection.execute("SELECT * FROM log ORDER BY position").fetchall()

                original = command("list-coworkers")
                self.assertEqual(original, "((person nil) (assistant (respond_to--message)) (clock nil))")
                self.assertNotIn("reviewer", original)
                before = log()
                create = ("duplicate-coworker", "--name", "reviewer", "--from", "assistant")
                self.assertEqual(command(*create), "reviewer")
                after = log()
                self.assertEqual(after[:-1], before)
                commit = json.loads(after[-1][1])
                self.assertIn(["list", ["symbol", "created_by"], ["symbol", actor]],
                              commit[3][1][4])
                roster = command("list-coworkers")
                self.assertIn("(reviewer (respond_to--message))", roster)
                self.assertIn("(assistant (respond_to--message))", roster)
                self.assertIn("duplicate-coworker", command(*create, fail=True))
                self.assertIn("unknown-coworker", command("duplicate-coworker", "--name", "other",
                                                           "--from", "missing", fail=True))
                self.assertEqual(log(), after)
                db = Path(folder) / "fresh.sqlite"
                self.assertEqual(command("list-coworkers"), original)

    def test_three_members_edit_and_reopen(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            db = root / "shared.sqlite"
            project = (HERE / "cwr.rbel.md").read_text()

            def run(actor, *args):
                (root / "cwr.rbel.md").write_text(
                    project.replace("project/caller 'person", f"project/caller '{actor}"))
                return json.loads(subprocess.check_output(
                    [CLI, "--graph", db, "--json", "graph", *args], cwd=root, text=True))

            run("assistant", "duplicate-coworker", "--name", "reviewer", "--from", "assistant")
            run("clock", "edit-coworker", "--name", "reviewer", "--default", "reviewer/alternate",
                "--instructions", "Check restart", "--model", "C")
            run("clock", "edit-coworker", "--name", "assistant", "--instructions", "Plan")
            reviewer = run("person", "show-coworker", "reviewer")
            self.assertEqual(reviewer["default"], "reviewer/alternate")
            route = reviewer["integrations"][1]
            self.assertEqual((route["instructions"], route["model"]), ("Check restart", "C"))
            self.assertEqual(reviewer["integrations"][0]["instructions"], "Implement")
            self.assertEqual(run("person", "show-coworker", "assistant")["integrations"][0]["instructions"], "Plan")
            with sqlite3.connect(db) as conn:
                edits = conn.execute("SELECT entry FROM log ORDER BY position DESC LIMIT 2").fetchall()
            for entry, in edits:
                self.assertIn(["list", ["symbol", "changed_by"], ["symbol", "clock"]],
                              json.loads(entry)[3][1][4])
            self.assertIn(["list", ["symbol", "created_by"], ["symbol", "assistant"]],
                          json.loads(edits[1][0])[3][1][4])

    def test_edit_current_copy(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            db = root / "saved.sqlite"
            project = (HERE / "cwr.rbel.md").read_text()
            (root / "cwr.rbel.md").write_text(project)

            def run(*args):
                return json.loads(subprocess.check_output(
                    [CLI, "--graph", db, "--json", "graph", *args], cwd=root, text=True))

            def show(name):
                return run("show-coworker", name)

            run("edit-coworker", "--name", "assistant", "--default", "alternate",
                "--instructions", "Run the tests")
            current = show("assistant")
            run("duplicate-coworker", "--name", "reviewer", "--from", "assistant")
            copy = show("reviewer")
            self.assertEqual(copy["default"], "reviewer/alternate")
            self.assertEqual(copy["integrations"], [
                dict(route, ref="reviewer/" + route["ref"]) for route in current["integrations"]])
            run("edit-coworker", "--name", "reviewer", "--model", "C",
                "--instructions", "Check restart")
            edited = show("reviewer")
            self.assertEqual(edited["integrations"][1]["model"], "C")
            self.assertEqual(edited["integrations"][1]["instructions"], "Check restart")
            self.assertEqual(show("assistant"), current)
            run("edit-coworker", "--name", "assistant", "--default", "assistant/codex")
            (root / "cwr.rbel.md").write_text(project.replace('"Implement"', '"New pack default"'))
            self.assertEqual(show("reviewer"), edited)
            self.assertEqual(show("assistant")["integrations"][0]["instructions"], "Implement")
            db = root / "new.sqlite"
            self.assertEqual(show("assistant")["integrations"][0]["instructions"], "New pack default")
            self.assertNotIn("reviewer", [row["ref"] for row in run("list-coworkers")])

    def test_graph_records(self):
        self.check_fixture("graph-replies.rbel.md", "records")

    def test_rbel_replies(self):
        with tempfile.TemporaryDirectory() as folder:
            db = Path(folder) / "graph.sqlite"

            def run(*args):
                return subprocess.check_output([CLI, "--graph", db, "--rbel", "graph", *args],
                                               cwd=HERE, text=True).strip()

            replies = run("run", "builder.rbel")
            roster = run("list-coworkers")
            ref = '(object ("ref" "builder"))'
            self.assertEqual(replies, f"(array {ref} {ref} {roster})")
            self.assertIn('("ref" "builder")', roster)
            self.assertIn('(object ("actions" (array)) ("ref" "person"))', roster)
            person = run("show-coworker", "person")
            self.assertIn('("instructions" null)', person)
            self.assertIn('("model" null)', person)
            self.assertIn('("instructions" "Run the tests after each change.")',
                          run("show-coworker", "builder"))

    def test_declared_numeric_model(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            project = (HERE / "cwr.rbel.md").read_text()
            (root / "cwr.rbel.md").write_text(project.replace('(model "A")', '(model 7)'))

            def show(flag):
                return subprocess.check_output(
                    [CLI, "--graph", ":memory:", flag, "graph", "show-coworker", "assistant"],
                    cwd=root, text=True)

            self.assertEqual(json.loads(show("--json"))["integrations"][0]["model"], 7)
            self.assertIn('("model" (number "7"))', show("--rbel"))

    def test_json_batch(self):
        with tempfile.TemporaryDirectory() as folder:
            db = Path(folder) / "batch.sqlite"

            def run(*args):
                return json.loads(subprocess.check_output(
                    [CLI, "--graph", db, "--json", "graph", *args], cwd=HERE, text=True))

            replies = run("run", "builder.rbel")
            roster = run("list-coworkers")
            self.assertEqual(replies, [{"ref": "builder"}, {"ref": "builder"}, roster])
            self.assertEqual(roster[0], {"ref": "person", "actions": []})
            route, = run("show-coworker", "person")["integrations"]
            self.assertIsNone(route["instructions"])
            self.assertIsNone(route["model"])

    def test_request_file(self):
        with tempfile.TemporaryDirectory() as folder:
            db = Path(folder) / "requests.sqlite"
            source = db.parent / "requests.rbel"

            def run(*args):
                return subprocess.run([CLI, "--graph", db, "graph", *args],
                                      cwd=HERE, text=True, capture_output=True)

            create = "(duplicate-coworker (name builder) (from assistant))\n"
            for invalid, problem in [
                ("(unknown)", "unknown-graph-operation"),
                ("(duplicate-coworker (name Builder) (from assistant))", "invalid-graph-fields"),
                ("(duplicate-coworker (name test) (from bad?))", "invalid-graph-fields"),
                ('(edit-coworker (name builder) (instructions "   "))', "invalid-graph-fields"),
                ('(edit-coworker (name builder) (model "\u00a0"))', "invalid-graph-fields"),
                ('(edit-coworker (name builder) (model "A") (model "B"))', "invalid-graph-fields"),
                ("(edit-coworker (name builder) (instructions (error 'evaluated)))", "invalid-graph-fields"),
                ("(list-coworkers (extra value))", "invalid-graph-fields"),
            ]:
                with self.subTest(invalid=invalid):
                    source.write_text(create + invalid)
                    result = run("run", source)
                    self.assertNotEqual(result.returncode, 0)
                    self.assertIn(problem, result.stderr)
                    with sqlite3.connect(db) as conn:
                        self.assertEqual(conn.execute("SELECT COUNT(*) FROM log").fetchone(), (0,))

            source.write_text(create + '(edit-coworker (model "C") (default builder/alternate)\n'
                              '  (name builder) (instructions "Check (restart)."))')
            result = run("run", source)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(json.loads(result.stdout), [{"ref": "builder"}] * 2)
            saved = json.loads(run("show-coworker", "builder").stdout)
            self.assertEqual(saved["default"], "builder/alternate")
            self.assertEqual(saved["integrations"][1]["model"], "C")
            self.assertEqual(saved["integrations"][1]["instructions"], "Check (restart).")

            # Runtime errors stop at the failing request. Earlier edits stand.
            source.write_text('(edit-coworker (name builder) (model "D"))\n' + create +
                              '(edit-coworker (name builder) (model "E"))')
            result = run("run", source)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("duplicate-coworker", result.stderr)
            saved = json.loads(run("show-coworker", "builder").stdout)
            self.assertEqual(saved["integrations"][1]["model"], "D")

    def test_json(self):
        with tempfile.TemporaryDirectory() as folder:
            db = Path(folder) / "graph.sqlite"

            document = db.parent / "cwr.rbel.md"
            project = (HERE / document.name).read_text()
            document.write_text(project)

            def command(*args):
                return subprocess.run([CLI, "--graph", db, "--json", "graph", *args],
                                      cwd=db.parent, text=True, capture_output=True)

            name = 'reviewer"one'
            create = ("duplicate-coworker", "--name", name, "--from", "assistant")
            result = command(*create)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(json.loads(result.stdout), {"ref": name})
            result = command("list-coworkers")
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(json.loads(result.stdout), [
                {"ref": "person", "actions": []},
                {"ref": "assistant", "actions": ["respond_to--message"]},
                {"ref": "clock", "actions": []},
                {"ref": name, "actions": ["respond_to--message"]},
            ])
            document.write_text(project.replace('"Implement"', '"Changed"').replace('"A"', '"New"'))
            saved = json.loads(command("show-coworker", name).stdout)["integrations"][0]
            self.assertEqual((saved["instructions"], saved["model"]), ("Implement", "A"))
            duplicate = command(*create)
            self.assertNotEqual(duplicate.returncode, 0)
            self.assertEqual(duplicate.stdout, "")
            self.assertIn("duplicate-coworker", duplicate.stderr)


if __name__ == "__main__":
    unittest.main()
