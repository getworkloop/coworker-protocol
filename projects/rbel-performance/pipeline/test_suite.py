"""Exercise evidence checks with saved reports. No timings or builds."""
from copy import deepcopy
import json
import unittest

from .common import PROJECT
from .suite import REPLAY_PHASES, benchmark_documents, compare_suites, parse_suite


RESULTS = PROJECT / "results"
MAIN = (RESULTS / "json-parallel/main/suite.txt").read_text()


def sample(median, **metadata):
    return dict(low=median, median=median, high=median, **metadata)


class SuiteTests(unittest.TestCase):
    def test_real_reports(self):
        base = parse_suite(MAIN)
        trial = parse_suite((RESULTS / "json-parallel/parameters/suite.txt").read_text())
        report = compare_suites(base, trial)
        self.assertEqual(base["correctness"], dict(median=85.13, low=83.62, high=85.91))
        self.assertEqual(report["original_counts"],
                         dict(met=107, missed=23, base_met=107, candidate_met=107))
        self.assertEqual(report["new_misses"], [])
        self.assertEqual(report["regressions"], ["bel-dedup-characters", "startup"])
        self.assertFalse(report["passed"])
        self.assertAlmostEqual(report["slowdowns_pct"]["correctness"], 352 / 85.13)
        self.assertAlmostEqual(report["slowdowns_pct"]["bootstrap-closure-calls"], 500 / 145)
        self.assertNotIn("bel-add-fractions", report["slowdowns_pct"])
        json.dumps(report, allow_nan=False)

    def test_single_correctness_run_and_historical_median(self):
        tiers = MAIN[MAIN.index("Target tier"):]
        current = parse_suite("Correctness (one run): 95.00 s\n" + tiers)
        self.assertEqual(current["correctness"], {"seconds": 95})
        self.assertEqual(compare_suites(parse_suite(MAIN), current)["regressions"], ["correctness"])
        self.assertTrue(compare_suites(current, current)["passed"])
        self.assertTrue(compare_suites(current, parse_suite(MAIN))["passed"])
        for prefix in ("Correctness (one run): 0.00 s", "Correctness (one run): nan s",
                       "Run 1: 85.00 s", "Correctness (one run): 95.00 s\nRun 2: 86.00 s",
                       "Correctness (one run): 95.00 s\ntest result: FAILED"):
            with self.subTest(prefix=prefix), self.assertRaises(ValueError):
                parse_suite(prefix + "\n" + tiers)

    def test_original_coverage_and_recheck_paths(self):
        original = parse_suite((RESULTS / "9e40623-suite.txt").read_text())
        docs = benchmark_documents()
        self.assertLessEqual(original["workloads"].keys(), docs.keys() | REPLAY_PHASES)
        self.assertFalse(REPLAY_PHASES & docs.keys())
        self.assertEqual(docs["bel-dedup-characters"], "areas/rbel/benchmark-0-micro.rbel.md")
        self.assertTrue(compare_suites(original, original)["passed"])

    def test_full_log_warnings(self):
        log = "warning: build\n --> file.rs:30\nFive optimized suite runs (seconds, excluding compilation)\n"
        log += MAIN.replace("Run 3:", "twotwowarning: reassigned\nRun 3:")
        self.assertEqual(parse_suite(log.replace("Target tier", "warning: replay\nTarget tier")),
                         parse_suite(MAIN))

    def test_incomplete_or_corrupt_evidence(self):
        row = MAIN.splitlines()[7]
        for old, replacement in [
            ("Run 2:", "Run 1:"), ("Run 5: 85.54 s", ""), ("Suite median", "Summary"),
            ("median 85.13", "median 85.14"), ("83.62–85.91", "83.61–85.91"),
            ("Run 1:", "test result: FAILED\nRun 1:"), ("ns/op", "ms/op"),
            ("tier 0-micro", "tier micro"), ("Target tier", "Tracking tier"),
            (row, ""), (row, row + "\n" + row), ("292.000000", "nan"),
            ("291.000000", "0.000000"), ("291.000000", "293.000000"),
            ("meets target", "uses buffer"), ("uses buffer", "meets target"),
            ("No workloads assigned.", ""), ("Tracking tier long", "Tracking tier 1s"),
        ]:
            with self.subTest(old=old, replacement=replacement), self.assertRaises(ValueError):
                parse_suite(MAIN.replace(old, replacement, 1))
        for invalid in ("", MAIN[MAIN.index("Target tier"):], MAIN.rstrip()[:-1], MAIN + MAIN):
            with self.assertRaises(ValueError):
                parse_suite(invalid)

    def test_threshold_and_additional_workloads(self):
        long = "added 1.000000 (1.000000–1.000000)"
        base = parse_suite(MAIN.rsplit("No workloads assigned.", 1)[0] + long)
        with self.assertRaises(ValueError):
            compare_suites(base, parse_suite(MAIN))
        base["correctness"] = sample(1)
        trial = deepcopy(base)
        for value in (1.1, 1.100001):
            trial["workloads"]["added"].update(sample(value))
            trial["correctness"] = sample(value)
            report = compare_suites(base, trial)
            self.assertEqual(report["regressions"], [] if value == 1.1 else ["added", "correctness"])
            self.assertEqual(report["passed"], value == 1.1)
            self.assertEqual(report["original_counts"]["base_met"], 107)
        trial["workloads"]["added"].update(tier="10s", status="meets target")
        with self.assertRaises(ValueError):
            compare_suites(base, trial)

    def test_new_misses_even_when_slowdown_is_small(self):
        base = parse_suite(MAIN)
        rows = {
            "bel-catch-throw": (999999, 1000000, "exceeds target"),
            "format-string-256": (1, 1.01, "uses buffer"),
            "examine_bell": (19.99, 20, "meets target"),
        }
        trial = deepcopy(base)
        for key, (a, b, label) in rows.items():
            base["workloads"][key].update(sample(a, status="meets target"))
            trial["workloads"][key].update(sample(b, status=label))
        report = compare_suites(base, trial)
        self.assertFalse(report["passed"])
        self.assertEqual(report["new_misses"], sorted(rows))
        self.assertEqual(report["regressions"], [])
        repeat = compare_suites(trial, trial)
        self.assertTrue(repeat["passed"])
        self.assertEqual(repeat["lost_before_baseline"], ["bel-catch-throw", "format-string-256"])

    def test_revalidate_on_comparison(self):
        base = parse_suite(MAIN)
        for change in (dict(unit="µs"), dict(tier="100ms"), dict(status="uses buffer"),
                       dict(low=float("nan")), dict(high=0)):
            trial = deepcopy(base)
            trial["workloads"]["format-string-256"].update(change)
            with self.subTest(change=change), self.assertRaises(ValueError):
                compare_suites(base, trial)
