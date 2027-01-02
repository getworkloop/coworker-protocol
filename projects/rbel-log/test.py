"""Run the RBel host in separate processes. Only the host touches SQLite."""
import select
import sqlite3
import subprocess
import sys
import tempfile
import unittest
from contextlib import closing
from pathlib import Path

HOST = Path(sys.argv.pop(1)).resolve() if len(sys.argv) > 1 else (
    Path(__file__).resolve().parent / "target/debug/rbel-log"
)

PRELUDE = r"""
(def show (value)
  (rbel/write-text (append (if value (to-text value) "nil") (list \lf)) rbel/stdout))
(def gate () (do (show 'ready) (rbel/read-line rbel/stdin)))
"""


def unary(n):
    """Construct the Bel representation used by legacy wire IDs."""
    sign = "-" if n < 0 else "+"
    cells = "t " * abs(n)
    return f"'(lit num ({sign} ({cells}) (t)) (+ nil (t)))"


class Log(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.count = 0

    def start(self, source):
        self.count += 1
        doc = self.root / f"client-{self.count}.rbel.md"
        doc.write_text(f"```rbel code=client\n{PRELUDE}{source}\n```\n")
        proc = subprocess.Popen([HOST, self.root / "log.db", doc], stdin=subprocess.PIPE,
                                stdout=subprocess.PIPE, bufsize=0)
        self.addCleanup(self.stop, proc)
        return proc

    def stop(self, proc):
        if proc.poll() is None:
            proc.kill()
        proc.wait(timeout=5)
        proc.stdin.close()
        proc.stdout.close()

    def line(self, proc, timeout=10):
        self.assertTrue(select.select([proc.stdout], [], [], timeout)[0], "reader stalled")
        return proc.stdout.readline().decode().rstrip("\n")

    def finish(self, proc):
        self.assertEqual(proc.wait(timeout=10), 0)
        self.assertEqual(proc.stdout.read(), b"")

    def run_doc(self, source, expected, timeout=10):
        p = self.start(source)
        self.assertEqual(self.line(p, timeout), expected)
        self.finish(p)

    def test_project_history(self):
        # Reuse real messages to exercise 600 reads without persisting a large log.
        # The second exchange occurs only in the middle, starting at message 301.
        project = Path(__file__).resolve().parents[1] / "echo"
        pair = '(console "oak") (echo "OAK")'
        middle = '(console "elm") (echo "ELM")'
        # The printer labels shared text on first use.
        first = '(console #1="oak") (echo #2="OAK")'
        repeated = '(console #1) (echo #2)'
        history = "(" + " ".join([first] + [repeated] * 149 + [middle] + [repeated] * 149) + ")"
        checks = [
            ("(history)", "nil"),
            ("""(ask 'echo "oak")""", '"OAK"'),
            ("""(ask 'echo "elm")""", '"ELM"'),
            ("(history)", f"({pair} {middle})"),
            # Hide message 301 and track the attempted prefix. The original
            # reader decides access. Restore visibility and check all 600.
            ("""(do (set refs (record/get (cwr/read--resource runner/owner runner/thread) 'message_refs)
                         target (third refs) copies nil)
                    (repeat 149 (set copies (append (take refs 2) copies)))
                    (bel/xdr (rest refs) (append copies (append (drop refs 2) copies)))
                    (set row (find (second (cwr/get--graph-state runner/graph))
                                    (function (r) (= (first r) target)))
                         readers (drop row 2) saved (first readers)
                         read-resource cwr/read--resource remaining refs)
                    (bel/xar readers '(mirror))
                    (rbel/set-unsafe cwr/read--resource
                      (function (owner ref)
                        (unless (identical? owner runner/owner) (error 'wrong-owner))
                        (unless (identical? ref runner/thread)
                          (unless (identical? ref (first remaining)) (error 'wrong-order))
                          (set remaining (rest remaining)))
                        (read-resource owner ref)))
                    (try msg (history) msg 'unexpected))""", "resource-unavailable"),
            ("(identical? remaining (drop refs 301))", "t"),
            ("(do (bel/xar readers saved) (set remaining refs) (history))", history),
            ("remaining", "nil"),
        ]
        source = "".join(form.replace("\n", " ") + "\n" for form, _ in checks)
        # Leave room for the unoptimized host used by the default test run.
        result = subprocess.run([HOST, "--project", project, self.root / "history.db"],
                                input=source, capture_output=True, text=True, timeout=600)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, "".join(f"=> {expected}\n" for _, expected in checks))

    def test_project_prints_stored_roster(self):
        (self.root / "cwr.rbel.md").write_text(
            "```rbel code\n(namespace nil)\n(define-function project/open () nil)\n```\n")
        p = subprocess.Popen([HOST, "--project", self.root, self.root / "log.db"],
                             stdin=subprocess.PIPE, stdout=subprocess.PIPE, bufsize=0)
        self.addCleanup(self.stop, p)
        roster = "((assistant (respond_to--message)) (reviewer (respond_to--message)))"
        p.stdin.write(f"(do (set roster-result '{roster}) 'ready)\n".encode())
        self.assertEqual(self.line(p, timeout=30), "=> ready")
        # Isolate printing from startup and parsing the symbol names.
        p.stdin.write(b"roster-result\n")
        self.assertEqual(self.line(p), f"=> {roster}")
        p.stdin.close()
        self.finish(p)

    def test_project_prints_stored_predicate_names(self):
        (self.root / "cwr.rbel.md").write_text(
            "```rbel code\n(namespace nil)\n(define-function project/open () nil)\n```\n")
        p = subprocess.Popen([HOST, "--project", self.root, self.root / "log.db"],
                             stdin=subprocess.PIPE, stdout=subprocess.PIPE, bufsize=0)
        self.addCleanup(self.stop, p)
        names = "((assistant (allowed?)) (reviewer (a?b)))"
        p.stdin.write(f"(do (set predicates '{names}) 'ready)\n".encode())
        self.assertEqual(self.line(p, timeout=30), "=> ready")
        p.stdin.write(b"predicates\n")
        rendered = self.line(p, timeout=2)
        self.assertEqual(rendered, f"=> {names}")
        p.stdin.write(f"(identical? (first (second (first '{rendered[3:]}))) 'allowed?)\n".encode())
        self.assertEqual(self.line(p), "=> t")
        p.stdin.close()
        self.finish(p)

    def test_plain_log_calls(self):
        self.run_doc("""(show (rbel/capability "log" '("read" "0")))""", "nil")
        self.run_doc("""(show (= (rbel/capability "log" '("append" "0" "null")) "1"))""", "t")
        for op in ("read", "follow"):
            self.run_doc(f"""(show (rbel/capability "log" '("{op}" "0")))""",
                         '("1" "null")')

    def test_follow_resume_and_catch_up(self):
        reader = self.start("""(show (log/read "log" 0))
                               (show (log/follow "log" 0))
                               (show (log/follow "log" 1))""")
        self.assertEqual(self.line(reader), "nil")
        writer = self.start("""(show (log/append "log" 0 'first))
                               (rbel/read-line rbel/stdin)""")
        self.assertEqual(self.line(writer), "1")
        self.stop(writer)
        self.assertEqual(self.line(reader), "(1 first)")
        self.stop(reader)
        self.run_doc("""(show (list (log/append "log" 1 'second)
                                    (log/append "log" 2 'third)))""", "(2 3)")
        resumed = self.start("""(show (log/read "log" 1))
                                (rbel/read-line rbel/stdin)
                                (show (log/follow "log" 2))
                                (show (log/follow "log" 3))
                                (show (log/read "log" 4))
                                (show (log/follow "log" 4))""")
        self.assertEqual(self.line(resumed), "(2 second)")
        self.run_doc("""(show (log/append "log" 3 'fourth))""", "4")
        resumed.stdin.write(b"go\n")
        for line in ["(3 third)", "(4 fourth)", "nil"]:
            self.assertEqual(self.line(resumed), line)
        self.run_doc("""(show (log/append "log" 4 'fifth))""", "5")
        self.assertEqual(self.line(resumed), "(5 fifth)")
        self.finish(resumed)

    def test_competing_writers(self):
        writers = [self.start(f"""(gate)
            (show (log/append "log" 0 '{name}))""") for name in ["a", "b"]]
        for p in writers:
            self.assertEqual(self.line(p), "ready")
        for p in writers:
            p.stdin.write(b"go\n")
        replies = [self.line(p) for p in writers]
        self.assertCountEqual(replies, ["1", "stale"])
        for p in writers:
            self.finish(p)
        winner = "ab"[replies.index("1")]
        self.run_doc('(show (list (log/read "log" 0) (log/read "log" 1)))',
                     f"((1 {winner}) nil)")

    def test_nil_is_a_record(self):
        self.run_doc('(show (log/append "log" 0 nil))', "1")
        self.run_doc('(show (= (log/read "log" 0) (list 1 nil)))', "t")
        self.run_doc('(show (log/read "log" 1))', "nil")

    def test_append_unary_ids_across_printer_limit(self):
        # Legacy wire IDs arrive as unary numbers. The old decimal printer
        # scanned the ID and base 10 together, stalling above 4096 cells.
        ids = (4086, 4087, 4089, -4087)
        for position, n in enumerate(ids):
            self.run_doc(f'(show (log/append "log" {position} {unary(n)}))',
                         str(position + 1))
        with closing(sqlite3.connect(self.root / "log.db")) as db:
            rows = db.execute("SELECT entry FROM log ORDER BY position").fetchall()
        self.assertEqual(rows, [(f'["integer","{n}"]',) for n in ids])

    def test_unary_integer_counts_non_t_cells(self):
        self.run_doc("""(show (log/append "log" 0 '(lit num (+ (a b) (t)) (+ nil (t)))))""", "1")
        self.run_doc('(show (second (log/read "log" 0)))', "2")

    def test_recovered_wire_ids(self):
        # Compare saved IDs with both legacy unary values and current JSON input.
        for position, n in enumerate((999, 1000, 9999, 10000, 12345)):
            with self.subTest(n=n):
                self.run_doc(f"""(show (log/append "log" {position}
                    (rbel/integer/from-text "{n}")))""", str(position + 1))
                setup = f"""(with (saved (second (log/read "log" {position}))
                                   wire {unary(n)}
                                   command (json/decode "[{n}]" (list (json/schema/types/array))))"""
                with self.subTest(check="version"):
                    self.run_doc(setup + """
                      (let rows (list (list (list 'id saved) (rbel/integer/from-text "12346") nil 'future)
                                      (list (list 'id saved) saved nil 'current))
                        (with (ref (list 'id wire) checkpoint wire)
                          (let hit (find rows (function ((key version readers data))
                                      (and (= ref key) (<= version checkpoint))))
                            (show (and (= saved (first command)) (first (drop hit 3))))))))""",
                                 "current", timeout=180)
                with self.subTest(check="json"):
                    self.run_doc(setup + """
                      (show (json/encode (list saved wire)
                        (list (json/schema/types/array)
                              (json/schema/items (json/schema/types/integer))))))""",
                                 f"[{n},{n}]", timeout=60)

    def test_list_tags(self):
        with sqlite3.connect(self.root / "log.db") as db:
            db.execute("CREATE TABLE log (position INTEGER PRIMARY KEY, entry TEXT NOT NULL) STRICT")
            db.executemany("INSERT INTO log VALUES (?, ?)", [
                (1, '["list","list",["list"],["list",["symbol","list"]]]'),
                (2, '["list",[]]'),
                (3, '["list",["unknown"]]'),
            ])
        self.run_doc("""(show (= (log/read "log" 0) (list 1 (list "list" nil '(list)))))""", "t")
        for position in (1, 2):
            with self.subTest(position=position):
                self.run_doc(f'(show (try problem (log/read "log" {position}) problem nil))',
                             "invalid-log-record")

    def test_old_integer_records(self):
        entry = '["list",["integer","0"],["integer","-17"],["integer","-10000"],["integer","9007199254740993"]]'
        path = self.root / "log.db"
        with sqlite3.connect(path) as db:
            db.execute("CREATE TABLE log (position INTEGER PRIMARY KEY, entry TEXT NOT NULL) STRICT")
            db.execute("INSERT INTO log VALUES (1, ?)", (entry,))
        self.run_doc("""(show (log/append "log" 1 (second (log/read "log" 0))))""", "2")
        self.run_doc("""(show (json/encode (second (log/read "log" 1))
            (list (json/schema/types/array)
                  (json/schema/items (json/schema/types/integer)))))""",
                     "[0,-17,-10000,9007199254740993]")
        with sqlite3.connect(path) as db:
            self.assertEqual(db.execute("SELECT entry FROM log WHERE position=2").fetchone(), (entry,))

    def test_data(self):
        value = r"""(list 'message "message" "hello 🚲" \a nil -17 (rbel/integer/from-text "9007199254740993")
                       '(err 'never-run) '(nested (1 2)))"""
        self.run_doc(f'(show (log/append "log" 0 {value}))', "1")
        self.run_doc(f'(show (= (log/read "log" 0) (list 1 {value})))', "t")


if __name__ == "__main__":
    unittest.main(verbosity=2)
