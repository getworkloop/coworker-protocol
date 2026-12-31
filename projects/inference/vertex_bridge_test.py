"""Offline checks for the lab budget. Run with python3 -B vertex_bridge_test.py."""
import sqlite3
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import vertex_bridge as bridge


class Budget(unittest.TestCase):
    def test_reopen_and_retry(self):
        with tempfile.TemporaryDirectory() as directory, patch.object(
            bridge, "STATE", Path(directory)
        ):
            with self.assertRaises(sqlite3.OperationalError):
                bridge.ledger()
            db = sqlite3.connect(Path(directory) / "calls.sqlite")
            with db:
                db.execute("CREATE TABLE calls(id TEXT PRIMARY KEY, reserved INTEGER NOT NULL)")
                db.executemany("INSERT INTO calls VALUES (?,?)", [
                    ("old", bridge.LIMIT - 3 * bridge.HOLD), ("previous", bridge.HOLD)
                ])
            db.close()
            db = bridge.ledger()
            self.assertTrue(bridge.reserve(db, "attempt"))
            with self.assertRaises(sqlite3.IntegrityError):
                bridge.reserve(db, "attempt")
            db.close()
            db = bridge.ledger()
            self.assertTrue(bridge.reserve(db, "last"))
            self.assertFalse(bridge.reserve(db, "over"))
            self.assertEqual(db.execute("SELECT sum(reserved) FROM calls").fetchone()[0],
                             bridge.LIMIT)
            db.close()


if __name__ == "__main__":
    unittest.main()
