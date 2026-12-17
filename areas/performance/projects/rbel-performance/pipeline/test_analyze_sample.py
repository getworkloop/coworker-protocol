"""Synthetic macOS sample reports. No sampler, binaries or archived inputs required."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from .analyze_sample import IDLE, annotate, classify


class SampleTests(unittest.TestCase):
    def test_evaluator_symbols_are_not_waits(self):
        for name in ("select_bindings", "select_branch", "_RNv10Activation15select_bindings",
                     "_RNv4base3aot13select_branch", "poll_ready", "kevent_handler",
                     "eval::select", "Thread_1  DispatchQueue_2: select", "work  (in poll)"):
            with self.subTest(name=name):
                self.assertEqual(classify(["Evaluator::run_step", name]), "EVALUATOR_DISPATCH")

    def test_real_wait_in_any_frame_takes_precedence(self):
        for name in ("select", "__select", "select$DARWIN_EXTSN", "__select_nocancel",
                     "poll", "__poll", "__read_nocancel", "kevent", "__kevent", "kevent64",
                     "kevent_qos", "mach_msg_trap", "mach_msg2_trap", "__psynch_cvwait",
                     "__semwait_signal"):
            with self.subTest(name=name):
                wait = f"{name}  (in libsystem_kernel.dylib) + 8  [0xabcd]"
                self.assertEqual(classify([name]), IDLE)
                self.assertEqual(classify(["eval::select_bindings", wait, "malloc"]), IDLE)

    def test_recursive_mixed_stacks_count_each_sample_once(self):
        lines = """Analysis of sampling native
Call graph:
    13 Thread_1
      13 Evaluator::run_step  (in native)
      + 10 _RNv10Activation15select_bindings  (in native) + 20
      +   7 _RNv10Activation15select_bindings  (in native) + 44
      +   ! 4 malloc  (in libsystem_malloc.dylib)
      +   ! 2 __select  (in libsystem_kernel.dylib)
      +   2 lookup_symbol  (in native)
      + 2 _RNv4base3aot13select_branch  (in native)
      +   1 __ulock_wait  (in libsystem_kernel.dylib)
    3 Thread_2
      2 poll  (in libsystem_kernel.dylib)
Total number in stack (recursive counted multiple):
    99 ignored""".splitlines()
        rows, errors, counts = annotate(lines)
        self.assertEqual(errors, [])
        self.assertEqual(counts, {"EVALUATOR_DISPATCH": 4, "MEMORY_MANAGEMENT": 4,
                                  "LOOKUP": 2, "LOCK_WAIT_RETAINED": 1, IDLE: 4,
                                  "UNKNOWN_ACTIVE_CANDIDATE": 1})
        self.assertEqual(sum(counts.values()), 16)
        self.assertEqual([r["exclusive_samples"] for r in rows], [0, 1, 1, 1, 4, 2, 2, 1, 1, 1, 2])
        self.assertEqual([r["raw"] for r in rows], lines[2:13])
        self.assertEqual(rows[5]["thread_root"], "Thread_1")
        self.assertEqual(rows[-1]["thread_root"], "Thread_2")

    def test_invalid_trees_withhold_totals(self):
        for report in ("", "Call graph:\n  1 Thread\n    unknown line", "Call graph:\n  1 a\n    2 b"):
            with self.subTest(report=report):
                _, errors, totals = annotate(report.splitlines())
                self.assertTrue(errors)
                self.assertIsNone(totals)

    def test_cli_preserves_saved_evidence(self):
        with tempfile.TemporaryDirectory() as tmp:
            report = Path(tmp) / "native.sample.txt"
            raw = b"Call graph:\n  1 eval::select_branch\n"
            report.write_bytes(raw)
            prefix = Path(tmp) / "review/tree"
            command = [sys.executable, "-B", Path(__file__).with_name("analyze_sample.py"),
                       report, "--output-prefix", prefix]
            subprocess.run(command, check=True)
            summary = prefix.with_suffix(".summary.json")
            saved = summary.read_bytes()
            self.assertEqual(json.loads(saved)["category_exclusive_sample_counts"],
                             {"EVALUATOR_DISPATCH": 1})
            self.assertEqual(report.read_bytes(), raw)
            self.assertTrue(prefix.with_suffix(".annotated.json").is_file())
            again = subprocess.run(command, capture_output=True)
            self.assertNotEqual(again.returncode, 0)
            self.assertEqual(summary.read_bytes(), saved)
