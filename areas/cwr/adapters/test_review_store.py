"""Run from the repository root with python3 -B -m areas.cwr.adapters.test_review_store."""
import os
import sqlite3
import subprocess
import tempfile
import unittest
from contextlib import closing
from pathlib import Path

from .review_store import operate


class ReviewStore(unittest.TestCase):
    def test_one_answer_for_old_and_new_evidence(self):
        with tempfile.TemporaryDirectory(dir=".") as directory:
            path = Path(directory).resolve().relative_to(Path.cwd()) / "review.sqlite"
            old = '["l",["l",["s","room"],["s","maple"]],["l",["s","seats"],4087]]'
            with closing(sqlite3.connect(path)) as db, db:
                operate(db, "create", ['["l",["l",["s","rubric"],["s","first"]]]'])
                operate(db, "add", [old, "[]", '["l",["s","grader"],["s","first"],[]]'])

            # Use the real writer for the second case. A second review
            # would expose the same decision twice to the blind reviewer.
            subprocess.run([
                os.environ.get("RBEL", "./coworkers/bin/rbel"), "--eval-with",
                "areas/cwr/scenarios/office/blind-check.rbel.md",
                f"""(with (path "{path}"
                         evidence (record/create 'room 'maple 'seats (rbel/integer/from-text "4087")))
                  (cwr/save--case path
                    (cwp/define--case 'new 1 'ordinary evidence)
                    'grader 'first (function (packet) nil))
                  (let packet (cwr/next--case path t)
                    (unless (= (record/get packet 'evidence) evidence)
                      (error 'wrong-evidence))
                    (cwr/answer--case path packet 'reviewer 2))
                  (when (cwr/next--case path) (error 'duplicate-review))
                  (unless (= (map (record/get (cwr/read--experiment path) 'cases)
                                (function (item) (record/get (record/get item 'human) 'score)))
                             '(2 2))
                    (error 'missing-answer)))""",
            ], check=True)

            with closing(sqlite3.connect(path)) as db:
                rows = db.execute("select evidence, answer from cases order by id").fetchall()
                self.assertEqual(rows[0][0], old)
                self.assertEqual(rows[1][0], "'((room maple) (seats 4087))")
                self.assertEqual(rows[0][1], rows[1][1])
                self.assertTrue(rows[0][1].startswith("'("))


if __name__ == "__main__":
    unittest.main()
