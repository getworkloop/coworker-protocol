"""Two independent CWR processes share only a disposable SQLite database."""
import select
import sqlite3
import subprocess
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
HOST = ROOT / "projects/rbel-log/target/debug/rbel-log"


class SharedRoster(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.db = Path(folder.name) / "graph.sqlite"

    def start(self, expected):
        client = subprocess.Popen([HOST, self.db, HERE / "shared.rbel.md"], cwd=ROOT,
                                  stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        self.addCleanup(self.stop, client)
        self.expect(client, expected)
        return client

    def stop(self, client):
        if client.poll() is None:
            client.kill()
        client.wait(timeout=10)
        client.stdin.close()
        client.stdout.close()

    def expect(self, client, expected, command=None):
        if command:
            print(command, file=client.stdin, flush=True)
        self.assertTrue(select.select([client.stdout], [], [], 120)[0], "client stalled")
        self.assertEqual(client.stdout.readline().strip(), expected, command)

    def test_shared_roster(self):
        first = self.start("original")
        second = self.start("original")
        self.expect(first, "reviewer", "create")
        self.expect(second, "reviewer", "sync")
        self.expect(second, "reviewer", "duplicate")
        self.expect(first, "reviewer", "sync")
        self.stop(first)
        self.stop(second)
        self.start("reviewer")
        self.start("reviewer")
        # Header, initial conversation batch, one registration.
        with sqlite3.connect(self.db) as conn:
            self.assertEqual(conn.execute("SELECT count(*) FROM log").fetchone(), (3,))

    def test_refresh_installs_copy_before_its_edit(self):
        writer = self.start("original")
        reader = self.start("original")
        self.expect(writer, "reviewer", "create")
        self.expect(writer, "edited", "edit")
        self.expect(reader, "edited", "sync")
        self.start("edited")

    def test_stale_writer_retries_from_committed_roster(self):
        first = self.start("original")
        second = self.start("original")
        self.expect(second, "staged", "race")
        self.expect(first, "reviewer", "create")
        self.expect(second, "both", "resume")
        self.expect(first, "both", "wait")
        self.start("both")


if __name__ == "__main__":
    unittest.main()
