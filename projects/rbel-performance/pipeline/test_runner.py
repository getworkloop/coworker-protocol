"""Regression tests for evidence handling. No GitHub, Nix or native build required."""
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from . import accept, ci, refresh
from .common import PROJECT, digest, save

SUITE = PROJECT / "results/json-parallel/parameters/suite.txt"
HEAD = "a" * 40
TREE = "b" * 40
BASE = "c" * 40


def pr_info():
    return dict(state="OPEN", number=12, headRefOid=HEAD, baseRefOid=BASE,
                baseRefName="main", mergeable="MERGEABLE", reviewDecision="",
                statusCheckRollup=[
                    {"__typename": "CheckRun", "workflowName": "RBel tests", "name": name,
                     "status": "COMPLETED", "conclusion": "SUCCESS",
                     "detailsUrl": f"https://github.com/{ci.REPO}/actions/runs/42/job/1"}
                    for name in ci.REQUIRED])


class VerificationTest(unittest.TestCase):
    def setUp(self):
        root = tempfile.TemporaryDirectory()
        self.addCleanup(root.cleanup)
        self.run_dir = Path(root.name)
        (self.run_dir / "suite.txt").write_bytes(SUITE.read_bytes())
        self.local = dict(commit=HEAD, tree=TREE, base=BASE, local_passed=True, blockers=[],
                          toolchain={"reference": "test"}, suite_sha256=digest(SUITE))
        save(self.run_dir / "local.json", self.local)

    def certify(self, info):
        with (patch.object(ci.subprocess, "run"), patch.object(ci, "output", return_value=json.dumps(info)),
              patch.object(ci, "checkout", return_value=dict(commit=HEAD, tree=TREE)),
              patch.object(ci, "git", return_value=BASE)):
            ci.certify(self.run_dir, 12)

    def test_allow_squash_only_with_matching_tree_and_evidence(self):
        self.certify(pr_info())
        tool = self.local["toolchain"]
        with patch.object(refresh, "git", return_value=TREE):
            self.assertEqual(refresh.reuse_suite(self.run_dir, TREE, tool), HEAD)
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
        save(self.run_dir / "local.json", {**self.local, "local_passed": False})
        with patch.object(ci.subprocess, "run") as gh, self.assertRaises(ValueError):
            ci.certify(self.run_dir, 12)
        gh.assert_not_called()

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
                  patch.object(refresh, "reuse_suite", return_value=HEAD if match else None),
                  patch.object(refresh, "run", side_effect=fake_suite) as suite,
                  patch.object(refresh, "build_native", side_effect=self.fake_native) as build,
                  patch.object(refresh, "measure_focus", return_value={"same-id": {}}) as measure):
                record = refresh.refresh(out, self.run_dir if match else None)
                self.assertEqual(suite.call_count, int(not match))
                build.assert_called_once_with(out)
                self.assertEqual(measure.call_count, len(refresh.FOCUS))
                self.assertEqual(len(record["focus_seconds"]), len(refresh.FOCUS))
                self.assertEqual(record["suite_sha256"], digest(SUITE))

    def fake_native(self, out):
        (out / "native").write_bytes(b"executable")
        return digest(out / "native")

    def test_interrupted_measurement_is_not_published(self):
        doc = self.run_dir / "fixture.rbel.md"
        doc.write_text("```rbel id=test example\n```\n")
        for i, invalid in enumerate(["", "test nan\n", "test 2\ntest 3\n", "another 1\n"]):
            with (self.subTest(invalid=invalid), self.assertRaises(ValueError),
                  patch.object(refresh.subprocess, "check_output", side_effect=["test 1\n"] * 4 + [invalid])):
                refresh.measure_focus("fake", doc, self.run_dir / f"out-{i}.txt")

    def test_repeat_siblings_together_and_keep_manual_blockers(self):
        with (patch.object(accept, "benchmark_documents", return_value={"a": "doc"}),
              patch.object(accept, "check_power"),
              patch.object(accept, "measure_pairs", return_value={
                  "a": {"gain_pct": -5}, "b": {"gain_pct": -11}}) as rerun):
            result = accept.recheck({"regressions": ["a", "correctness", "startup"]},
                                    {"doc": {"a": {"gain_pct": -12}, "b": {"gain_pct": -12}}},
                                    "old", "new", self.run_dir)
            rerun.assert_called_once()
            self.assertEqual(result["unresolved"], ["correctness", "startup", "doc / b"])
