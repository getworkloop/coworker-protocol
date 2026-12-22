"""Exercise cache policy without network access or a running graph."""
from pathlib import Path
import json
import os
import sqlite3
import tempfile
import unittest
from unittest.mock import patch

import refresh_snapshot as manager
import switch


class Snapshots(unittest.TestCase):
    def setUp(self):
        home = tempfile.TemporaryDirectory()
        self.addCleanup(home.cleanup)
        self.enterContext(patch.dict(os.environ, HOME=str(Path(home.name).resolve())))
        self.root = Path(home.name).resolve() / "release"
        self.room = self.root.parent / "room"
        self.room.mkdir()
        self.cache = switch.snapshot_dir(self.room, self.root)
        self.enterContext(patch.object(manager, "staged", return_value=self.root))
        self.path = self.room / "launch-v4.sqlite"
        self.db = sqlite3.connect(self.path)
        self.addCleanup(self.db.close)
        self.db.execute("create table log(position integer primary key, entry text)")
        self.append(1)

    def append(self, count):
        self.db.executemany("insert into log(entry) values (?)", [("sample",)] * count)
        self.db.commit()

    def worker(self, root, copy, stage, build):
        self.assertNotEqual(copy, self.path)
        with switch.database(copy) as db:
            position = manager.head(db)
        if build:
            (stage / "state").write_bytes(position.to_bytes(8, "little"))
        return 0.1

    def refresh(self):
        with patch.object(manager, "worker", self.worker):
            return manager.refresh(self.room)["status"]

    def test_worker_greeting_across_release_switch(self):
        with patch.object(manager.subprocess, "run") as run:
            result = run.return_value
            result.returncode = 0
            result.stderr = b"snapshot verified"
            for greeting in (b'(ready)\n', b'(array "ready")\n', b'["ready"]\n'):
                result.stdout = greeting
                manager.worker(self.root, self.path, self.cache, False)
            result.stdout = b'(ready)\nextra\n'
            with self.assertRaisesRegex(RuntimeError, "Snapshot worker failed"):
                manager.worker(self.root, self.path, self.cache, False)

    def test_refresh_threshold_and_repair(self):
        self.assertEqual(self.refresh(), "published")
        self.append(9)
        self.assertEqual(self.refresh(), "current")
        self.append(1)
        self.assertEqual(self.refresh(), "published")
        (self.cache / "state").write_bytes(b"bad")
        self.assertEqual(self.refresh(), "published")
        self.assertEqual(manager.head(self.db), 11)
        self.assertEqual(self.refresh(), "current")

    def test_failed_verification_keeps_previous_snapshot(self):
        self.refresh()
        old = manager.fingerprint(self.cache)
        self.append(10)
        def fail(root, copy, stage, build):
            if not build:
                raise RuntimeError("failed verification")
            return self.worker(root, copy, stage, build)
        with patch.object(manager, "worker", fail), self.assertRaisesRegex(RuntimeError, "failed verification"):
            manager.refresh(self.room)
        status = json.loads((self.cache / "refresh.json").read_text())
        self.assertEqual(status["status"], "failed")
        self.assertEqual(status["failures"], 1)
        self.assertNotIn("failed verification", str(status))
        self.assertEqual(manager.fingerprint(self.cache), old)
        self.assertEqual(self.refresh(), "published")
        recovered = json.loads((self.cache / "refresh.json").read_text())
        self.assertEqual(recovered["failures"], 0)
        self.assertEqual(recovered["lastFailure"], status["lastFailure"])
        self.assertFalse(list(self.cache.glob("tmp*")))

    def test_launcher_scope_and_disabling(self):
        self.refresh()
        def selected(room, root):
            with patch.object(switch, "staged", return_value=root), patch.object(os, "execv"), patch.dict(os.environ, RBEL_BUILD_CACHE="1"):
                os.environ.pop("RBEL_GRAPH_CACHE", None)
                switch.serve(room, Path("deno"), [])
                self.assertNotIn("RBEL_BUILD_CACHE", os.environ)
                return os.environ.get("RBEL_GRAPH_CACHE")
        self.assertEqual(selected(self.room, self.root), str(self.cache))
        self.assertIsNone(selected(self.room, self.root.parent / "different"))
        self.assertIsNone(selected(self.room.parent / "other", self.root))
        (self.cache / "disabled").touch()
        self.assertEqual(self.refresh(), "disabled")
        self.assertIsNone(selected(self.room, self.root))


if __name__ == "__main__":
    unittest.main()
