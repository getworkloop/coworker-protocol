import json
from pathlib import Path
import shutil
import subprocess
import sys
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

    def test_report_identifies_only_the_patched_worker(self):
        base = shutil.copytree(self.root, self.out / "baseline")
        graph = shutil.copytree(self.root, self.out / "graph9")
        (graph / q.APP / "cwr.rbel.md").write_text("patched")
        with patch("qualify.variant", return_value=graph), patch("qualify.check_key"), \
                patch("qualify.run"), patch("qualify.replay", return_value=[1, 2]), \
                patch("qualify.checks", return_value=[1, 2]), patch("builtins.print"):
            q.qualify(self.out, base, self.root, "a" * 40, "b" * 40)

        report = json.loads((self.out / "report.json").read_text())
        self.assertEqual(report["baseline"]["patches"], {})
        self.assertEqual(report["standard"]["patches"], {})
        self.assertEqual(report["graph9"]["patches"], {"graph9.patch": q.digest(q.PATCH)})
        self.assertEqual(report["graph9"], json.loads((graph / "graph-release.json").read_text()))

    def test_timeout_runs_disposable_service_cleanup(self):
        script = """from pathlib import Path
import time
try:
    Path('started').touch()
    time.sleep(60)
finally:
    Path('cleaned').touch()
"""
        with tempfile.TemporaryFile() as log, self.assertRaises(subprocess.TimeoutExpired):
            q.exercise([sys.executable, "-c", script], self.root, log, 1)
        self.assertTrue((self.root / "started").exists())
        self.assertTrue((self.root / "cleaned").exists())

    @patch.dict("os.environ", {"RBEL_GRAPH_CACHE": "live", "TEAMWORKLOOP_CODEX_HOME": "live"})
    def test_disposable_process_ignores_host_settings(self):
        script = "import os; assert not {'RBEL_GRAPH_CACHE', 'TEAMWORKLOOP_CODEX_HOME'} & os.environ.keys()"
        with tempfile.TemporaryFile() as log:
            q.exercise([sys.executable, "-c", script], self.root, log, 10)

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
