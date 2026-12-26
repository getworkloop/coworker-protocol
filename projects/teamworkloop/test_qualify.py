import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import qualify as q


class Qualification(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.out = Path(tmp.name)
        self.root = self.out / "standard"
        (self.root / q.HOST).parent.mkdir(parents=True)
        (self.root / q.HOST).write_bytes(b"example")
        (self.root / q.APP).mkdir(parents=True)
        self.worker = self.root / q.APP / "cwr.rbel.md"
        self.worker.write_text("original")

    def test_record(self):
        record = q.manifest(self.root, "a" * 40, q.PATCH)
        self.assertEqual(record["patches"], {"graph9.patch": q.digest(q.PATCH)})
        self.assertEqual(record["binarySha256"], q.digest(self.root / q.HOST))
        self.assertEqual(record, json.loads((self.root / "graph-release.json").read_text()))

    def test_patch_conflict_stops_before_testing(self):
        with self.assertRaises(q.subprocess.CalledProcessError):
            q.qualify(self.out, None, self.root, "a" * 40, "b" * 40)
        self.assertFalse((self.out / "report.json").exists())
        self.assertEqual(self.worker.read_text(), "original")

    @patch("qualify.exercise")
    def test_both_readers_required(self, run):
        def simulate(args, root, stdout, timeout):
            stdout.write("Verified replay in 123 ms\n")
        run.side_effect = simulate
        with self.assertRaises(RuntimeError):
            q.replay(self.root, self.out)


if __name__ == "__main__":
    unittest.main()
