"""Run the RBel host in separate processes. Only the host touches SQLite."""
import select
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HOST = Path(sys.argv.pop(1)).resolve() if len(sys.argv) > 1 else (
    Path(__file__).resolve().parent / "target/debug/rbel-log"
)

PRELUDE = r"""
(def show (value)
  (rbel/write-text (append (if value (to-text value) "nil") (list \lf)) rbel/stdout))
(def gate () (do (show 'ready) (rbel/read-line rbel/stdin)))
"""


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

    def line(self, proc):
        self.assertTrue(select.select([proc.stdout], [], [], 10)[0], "reader stalled")
        return proc.stdout.readline().decode().rstrip("\n")

    def finish(self, proc):
        self.assertEqual(proc.wait(timeout=10), 0)
        self.assertEqual(proc.stdout.read(), b"")

    def run_doc(self, source, expected):
        p = self.start(source)
        self.assertEqual(self.line(p), expected)
        self.finish(p)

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

    def test_data(self):
        value = r"""(list 'message "message" "hello 🚲" \a nil -17 (rbel/integer/from-text "9007199254740993")
                       '(err 'never-run) '(nested (1 2)))"""
        self.run_doc(f'(show (log/append "log" 0 {value}))', "1")
        self.run_doc(f'(show (= (log/read "log" 0) (list 1 {value})))', "t")


if __name__ == "__main__":
    unittest.main(verbosity=2)
