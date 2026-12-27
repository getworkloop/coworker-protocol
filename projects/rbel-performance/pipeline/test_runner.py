"""Regression tests for evidence handling. No GitHub, Nix or native build required."""
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from . import accept, ci, refresh
from .common import FOCUS, MICRO, PROJECT, digest, save
from .pairs import workloads
from .suite import compare_suites, parse_suite

SUITE = PROJECT / "results/json-parallel/parameters/suite.txt"
HEAD = "a" * 40
TREE = "b" * 40
BASE = ci.policy.FROZEN


def pr_info():
    return dict(state="OPEN", number=12, headRefOid=HEAD, baseRefOid=BASE,
                baseRefName="main", mergeable="MERGEABLE", reviewDecision="",
                statusCheckRollup=[
                    {"__typename": "CheckRun", "workflowName": ci.NAMES["workflow"], "name": name,
                     "status": "COMPLETED", "conclusion": "SUCCESS",
                     "detailsUrl": f"https://github.com/{ci.REPO}/actions/runs/42/job/1"}
                    for name in ci.REQUIRED])


class RequiredChecksTest(unittest.TestCase):
    def test_job_policy(self):
        jobs = dict(ci.NAMES["jobs"])
        self.assertEqual(ci.required_checks(dict(jobs, optional="Extra")), ci.REQUIRED)
        for key in ("documents", "actions", "reference-behavior"):
            with self.subTest(key=key), self.assertRaises(KeyError):
                ci.required_checks({k: v for k, v in jobs.items() if k != key})
        jobs["terraform"] = jobs["native-tests"]
        with self.assertRaises(ValueError):
            ci.required_checks(jobs)
        del jobs["terraform"]
        with self.assertRaises(KeyError):
            ci.required_checks(jobs)


class VerificationTest(unittest.TestCase):
    def setUp(self):
        root = tempfile.TemporaryDirectory()
        self.addCleanup(root.cleanup)
        self.run_dir = Path(root.name)
        (self.run_dir / "suite.txt").write_bytes(SUITE.read_bytes())
        key = "json-decode-string-1"
        suite = parse_suite(SUITE.read_text())
        self.local = dict(commit=HEAD, tree=TREE, base=BASE, local_passed=True, blockers=[],
                          toolchain={"reference": "test"}, suite_sha256=digest(SUITE),
                          document=str(MICRO), group_size=3, primaries=[key], thresholds={key: 3},
                          screening={key: dict(gain_pct=5, wins=4, groups=5, group_size=3)},
                          confirmation={key: dict(gain_pct=6, wins=9, groups=10, group_size=3)},
                          secondary={str(doc): {k: dict(gain_pct=1) for k in workloads(doc)} for doc in FOCUS},
                          native_checks=dict(focused=66, disabled=4, examples=29, cli=35, pty=11, ci=6),
                          wasm_checks=dict(cli=65, json=12, arithmetic=18, dispatch=35),
                          policy=ci.policy.POLICY, frozen_commit=BASE,
                          comparison=compare_suites(suite, suite), recheck=ci.policy.assess({}))
        self.save_local(self.local)

    def save_local(self, local):
        save(self.run_dir / "local.json", local)
        save(self.run_dir / "local.sha256.json", {"sha256": digest(self.run_dir / "local.json")})

    def certify(self, info, review=None):
        with (patch.object(ci.subprocess, "run"), patch.object(ci, "output", return_value=json.dumps(info)),
              patch.object(ci, "checkout", return_value=dict(commit=HEAD, tree=TREE)),
              patch.object(ci, "git", return_value=BASE)):
            ci.certify(self.run_dir, 12, review)

    def test_advisory_requires_caller_evidence_through_reuse(self):
        key = next(k for k in workloads(MICRO) if k not in self.local["primaries"])
        self.local["secondary"][str(MICRO)][key]["gain_pct"] = -12
        self.save_local(self.local)
        with self.assertRaisesRegex(ValueError, "Incomplete .* repeats"):
            self.certify(pr_info(), "caller measured")
        rows = {k: dict(groups=10, group_size=1, gain_pct=0, saving_seconds=0) for k in workloads(MICRO)}
        rows[key].update(gain_pct=-12, saving_seconds=-1e-7)
        self.local["recheck"] = ci.policy.assess({str(MICRO): rows})
        self.save_local(self.local)
        with self.assertRaisesRegex(ValueError, "caller-review"):
            self.certify(pr_info(), "  ")
        self.assertFalse((self.run_dir / "verification.json").exists())
        self.certify(pr_info(), "Caller replay 1 ms before and after")
        path = self.run_dir / "verification.json"
        record = json.loads(path.read_text())
        self.assertIn("1 ms", record.pop("caller_review"))
        save(path, record)
        with patch.object(refresh, "git", return_value=TREE), self.assertRaisesRegex(ValueError, "review"):
            refresh.reuse_suite(self.run_dir, TREE, self.local["toolchain"])
        rows[key]["saving_seconds"] = -5e-7
        self.save_local(self.local)
        with self.assertRaisesRegex(ValueError, "inconsistent"):
            self.certify(pr_info(), "caller measured")

    def test_legacy_pass_must_be_reassessed_for_new_certification(self):
        del self.local["policy"]
        self.save_local(self.local)
        with self.assertRaisesRegex(ValueError, "reassess"):
            self.certify(pr_info())

    def test_allow_squash_only_with_matching_tree_and_evidence(self):
        self.certify(pr_info())
        tool = self.local["toolchain"]
        with patch.object(refresh, "git", return_value=TREE):
            self.assertEqual(refresh.reuse_suite(self.run_dir, TREE, tool), self.local)
            self.assertIsNone(refresh.reuse_suite(None, TREE, tool))
            self.assertIsNone(refresh.reuse_suite(self.run_dir, "d" * 40, tool))
            self.assertIsNone(refresh.reuse_suite(self.run_dir, TREE, {}))
            (self.run_dir / "suite.txt").write_text("partial")
            with self.assertRaises(ValueError):
                refresh.reuse_suite(self.run_dir, TREE, tool)

    def test_edited_evidence_never_authorizes_reuse(self):
        self.certify(pr_info())
        for name in ("local.json", "ci.json"):
            path = self.run_dir / name
            saved = path.read_bytes()
            path.write_text("{}")
            with (self.subTest(file=name), patch.object(refresh, "git", return_value=TREE),
                  self.assertRaises(ValueError)):
                refresh.reuse_suite(self.run_dir, TREE, self.local["toolchain"])
            path.write_bytes(saved)

    def test_missing_stale_or_unrelated_checks(self):
        for change in [dict(baseRefOid="other"), dict(headRefOid="other"), dict(number=13),
                       dict(reviewDecision="CHANGES_REQUESTED"), dict(mergeable="UNKNOWN"),
                       dict(statusCheckRollup=[]), dict(baseRefName="other")]:
            with self.subTest(change=change), self.assertRaises(ValueError):
                self.certify({**pr_info(), **change})
        for field, value in [("status", "PENDING"), ("conclusion", "FAILURE"),
                             ("workflowName", "other"), ("detailsUrl", "untrusted")]:
            info = pr_info()
            info["statusCheckRollup"][0][field] = value
            with self.subTest(field=field), self.assertRaises(ValueError):
                self.certify(info)
        self.assertFalse((self.run_dir / "verification.json").exists())

    def test_failed_local_checks_never_wait_for_github(self):
        self.save_local({**self.local, "local_passed": False})
        with patch.object(ci.subprocess, "run") as gh, self.assertRaises(ValueError):
            ci.certify(self.run_dir, 12)
        gh.assert_not_called()

    def test_positive_flag_is_insufficient_for_certification(self):
        for change in [dict(primaries=[]), dict(native_checks={}), dict(wasm_checks={}),
                       dict(comparison={"new_misses": ["case"]}), dict(secondary={}),
                       dict(screening={}), dict(recheck={"unresolved": ["case"]}),
                       dict(thresholds={"json-decode-string-1": 9})]:
            self.save_local({**self.local, **change})
            with self.subTest(change=change), self.assertRaises((ValueError, KeyError)):
                self.certify(pr_info())
        self.assertFalse((self.run_dir / "verification.json").exists())

    def test_preflight_bound_to_verified_tests(self):
        self.local.update(rust_filters=["case"], tests_sha256="abc",
                          preflight=dict(filters=["case"], passed=1, tests_sha256="def"))
        self.save_local(self.local)
        with self.assertRaisesRegex(ValueError, "another build"):
            self.certify(pr_info())

    def test_parallel_refresh_waits_for_both_binaries(self):
        from threading import Barrier
        ready = Barrier(2, timeout=5)
        start = {"tree": TREE, "commit": "e" * 40}
        out = self.run_dir / "parallel"

        def native(path):
            ready.wait()
            return self.fake_native(path)

        def run(log, script, *args):
            if script.name == "build.sh":
                ready.wait()
                args[0].write_bytes(b"tests")
            else:
                self.assertTrue(all(p.is_file() for p in args[1:]))
                log.write_bytes(SUITE.read_bytes())

        with (patch.object(refresh, "checkout", return_value=start),
              patch.object(refresh, "git", side_effect=["main", start["commit"], start["commit"]]),
              patch.object(refresh, "check_power"), patch.object(refresh, "toolchain", return_value={}),
              patch.object(refresh, "build_native", side_effect=native),
              patch.object(refresh, "measure_focus", return_value={}),
              patch.object(refresh, "run", side_effect=run)):
            result = refresh.refresh(out, jobs=2)
        self.assertEqual(result["suite_sha256"], digest(SUITE))
        self.assertEqual(set(result["task_seconds"]), {"Test build", "Native build"})

    def test_full_refresh_unless_verified(self):
        start = {"tree": TREE, "commit": "e" * 40}
        def git(*args):
            return "main" if args[0] == "branch" else start["commit"]
        def fake_suite(log, *args):
            log.write_bytes(SUITE.read_bytes())
        for match in [False, True]:
            if match:
                self.certify(pr_info())
            out = self.run_dir / str(match)
            with (patch.object(refresh, "checkout", return_value=start),
                  patch.object(refresh, "git", side_effect=git),
                  patch.object(refresh, "check_power"), patch.object(refresh, "toolchain", return_value={}),
                  patch.object(refresh, "reuse_suite", return_value=(
                      {**self.local, "document": "custom.rbel.md"} if match else None)),
                  patch.object(refresh, "run", side_effect=fake_suite) as suite,
                  patch.object(refresh, "build_native", side_effect=self.fake_native) as build,
                  patch.object(refresh, "measure_focus", return_value={"same-id": {}}) as measure):
                record = refresh.refresh(out, self.run_dir if match else None)
                self.assertEqual(suite.call_count, 0 if match else 2)
                if not match:
                    self.assertEqual(suite.call_args_list[0].args[2:], (out / "tests", "--test"))
                    self.assertEqual(suite.call_args.args[2:], ("--prebuilt", out / "tests", out / "native"))
                build.assert_called_once_with(out)
                self.assertEqual(measure.call_count, len(refresh.FOCUS) + int(match))
                self.assertEqual(len(record["focus_seconds"]), len(refresh.FOCUS) + int(match))
                self.assertEqual("custom.rbel.md" in record["focus_seconds"], match)
                self.assertEqual(record["suite_sha256"], digest(SUITE))

    def fake_native(self, out):
        (out / "native").write_bytes(b"executable")
        return digest(out / "native")

    def test_refresh_rejects_suite_replaced_during_rebuild(self):
        start = {"tree": TREE, "commit": "e" * 40}
        def build(out):
            (out / "suite.txt").write_text("changed")
            return self.fake_native(out)
        with (patch.object(refresh, "checkout", return_value=start),
              patch.object(refresh, "git", side_effect=["main", start["commit"], start["commit"]]),
              patch.object(refresh, "check_power"), patch.object(refresh, "toolchain", return_value={}),
              patch.object(refresh, "reuse_suite", return_value=self.local),
              patch.object(refresh, "build_native", side_effect=build),
              patch.object(refresh, "measure_focus", return_value={}),
              self.assertRaisesRegex(ValueError, "changed during refresh")):
            refresh.refresh(self.run_dir / "refresh", self.run_dir)
        self.assertFalse((self.run_dir / "refresh/baseline.json").exists())

    def test_interrupted_measurement_is_not_published(self):
        doc = self.run_dir / "fixture.rbel.md"
        doc.write_text("```rbel id=test example\n```\n")
        for i, invalid in enumerate(["", "test nan\n", "test 2\ntest 3\n", "another 1\n"]):
            with (self.subTest(invalid=invalid), self.assertRaises(ValueError),
                  patch.object(refresh.subprocess, "check_output", side_effect=["test 1\n"] * 4 + [invalid])):
                refresh.measure_focus("fake", doc, self.run_dir / f"out-{i}.txt")

    def test_repeat_siblings_together_and_keep_manual_blockers(self):
        with (patch.object(accept.policy, "benchmark_documents", return_value={"a": "doc"}),
              patch.object(accept, "check_power"),
              patch.object(accept, "measure_pairs", return_value={
                  "a": {"gain_pct": -5}, "b": {"gain_pct": -11, "saving_seconds": -0.000001}}) as rerun):
            result = accept.recheck({"regressions": ["a", "correctness", "startup"]},
                                    {"doc": {"a": {"gain_pct": -12}, "b": {"gain_pct": -12}}},
                                    "old", "new", self.run_dir)
            rerun.assert_called_once()
            self.assertEqual(result["unresolved"], ["correctness", "startup", "doc / b"])

    def test_repeat_discovers_another_regression_in_the_same_document(self):
        readings = {"a": {"gain_pct": 0}, "b": {"gain_pct": -18, "saving_seconds": -0.000001}}
        with (patch.object(accept.policy, "benchmark_documents", return_value={"a": "doc", "b": "doc"}),
              patch.object(accept, "check_power"),
              patch.object(accept, "measure_pairs", return_value=readings)):
            result = accept.recheck({"regressions": ["a"]}, {}, "old", "new", self.run_dir)
            self.assertEqual(result["measurements"]["doc"], readings)
            self.assertEqual(result["unresolved"], ["doc / b"])
