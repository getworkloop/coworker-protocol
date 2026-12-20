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
                create = ("create-coworker", "--name", "reviewer", "--integration", "assistant/codex")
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
                self.assertIn("unknown-integration", command("create-coworker", "--name", "other",
                                                           "--integration", "missing", fail=True))
                self.assertEqual(log(), after)
                db = Path(folder) / "fresh.sqlite"
                self.assertEqual(command("list-coworkers"), original)

    def test_json(self):
        with tempfile.TemporaryDirectory() as folder:
            db = Path(folder) / "graph.sqlite"

            def command(*args):
                return subprocess.run([CLI, "--graph", db, "--json", "graph", *args],
                                      cwd=HERE, text=True, capture_output=True)

            name = 'reviewer"one'
            create = ("create-coworker", "--name", name, "--integration", "assistant/codex")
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
            duplicate = command(*create)
            self.assertNotEqual(duplicate.returncode, 0)
            self.assertEqual(duplicate.stdout, "")
            self.assertIn("duplicate-coworker", duplicate.stderr)


if __name__ == "__main__":
    unittest.main()
