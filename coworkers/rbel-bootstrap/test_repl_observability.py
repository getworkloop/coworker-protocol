#!/usr/bin/env python3
"""Exercise interactive observability across top-level evaluations."""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
BINARY = os.environ.get("RBEL_TEST_BINARY")


@unittest.skipUnless(BINARY, "set RBEL_TEST_BINARY to the built runtime")
class ReplObservability(unittest.TestCase):
    def run_forms(self, *forms):
        return subprocess.run([BINARY, "--eval", *forms], cwd=ROOT, text=True,
                              capture_output=True, timeout=60)

    def test_profile_discovers_new_functions_across_evaluations(self):
        result = self.run_forms("(std/profile/start)",
                                "(def observe-test/hot () 'done)",
                                "(observe-test/hot)", "(observe-test/hot)",
                                "(std/profile/stop)")
        self.assertEqual(result.returncode, 0, result.stderr)
        row = next(row for row in result.stdout.splitlines()
                   if row.startswith("function\tobserve-test/hot\t"))
        self.assertEqual(row.split("\t")[2:4], ["2", "2"])

    def test_profile_continues_after_nested_load(self):
        with tempfile.TemporaryDirectory(dir=ROOT) as tmp:
            fixture = Path(tmp) / "nested.rbel.md"
            fixture.write_text("```rbel code\n(set observe-test/loaded 'yes)\n```\n")
            result = self.run_forms("(def observe-test/after-load () 'done)",
                                    f'(def observe-test/main () (observe-test/after-load) (bel/load "{fixture.relative_to(ROOT)}") (observe-test/after-load))',
                                    "(std/profile/start)", "(observe-test/main)",
                                    "(std/profile/stop)")
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertIn("function\tobserve-test/after-load\t2\t2\t", result.stdout)

    def test_trace_spans_evaluations_and_stops_cleanly(self):
        result = self.run_forms("(std/trace/start)", "(list 'one)", "(list 'two)",
                                "(std/trace/stop)")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout.count("\tbegin\t1\t0\tlist\t"), 1)
        self.assertEqual(result.stdout.count("\tstop\t0\t0\t"), 1)
        self.assertNotIn("\tstd/trace/stop\t", result.stdout)

    def test_nested_trace_stop_closes_open_spans(self):
        result = self.run_forms("(std/trace/start)", "(do (std/trace/stop))")
        self.assertEqual(result.returncode, 0, result.stderr)
        rows = result.stdout.splitlines()
        starts = {row.split("\t")[2] for row in rows if "\tbegin\t" in row}
        ends = {row.split("\t")[2] for row in rows if "\tend\t" in row}
        self.assertTrue(starts)
        self.assertEqual(starts, ends)
        self.assertIn("\tstopped\t", result.stdout)

    def test_file_output_and_refusal_to_overwrite(self):
        with tempfile.TemporaryDirectory() as tmp:
            for mode in ("profile", "trace"):
                path = Path(tmp) / f"{mode}.tsv"
                start = f'(std/{mode}/start "{path}")'
                stop = f"(std/{mode}/stop)"
                result = self.run_forms(start, "(list 'x)", stop)
                self.assertEqual(result.returncode, 0, result.stderr)
                contents = path.read_text()
                self.assertIn("function\tname" if mode == "profile" else "\tbegin\t", contents)
                self.assertEqual(path.stat().st_mode & 0o777, 0o600)
                retry = self.run_forms(start)
                self.assertNotEqual(retry.returncode, 0)
                self.assertEqual(path.read_text(), contents)

    def test_double_start_and_stop_without_start_fail(self):
        for mode in ("profile", "trace"):
            start = f"(std/{mode}/start)"
            stop = f"(std/{mode}/stop)"
            self.assertNotEqual(self.run_forms(stop).returncode, 0)
            self.assertNotEqual(self.run_forms(start, start).returncode, 0)


if __name__ == "__main__":
    unittest.main()
