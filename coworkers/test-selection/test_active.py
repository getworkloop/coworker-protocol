import json
import os
from pathlib import Path
import tempfile
import unittest
import prepare
from unittest.mock import patch

import active
from prepare import candidate_catalog
from shadow import historical


class Selection(unittest.TestCase):
    refs = ["~@/areas/rbel/test-a.rbel.md#example", "~@/areas/rbel/test-native.rbel.md#native-other"]
    registry = '```rbel example=native-other\n(rust/test "other")\n=> t\n```\n'
    cases = [dict(ref=refs[0]), dict(ref=refs[1], example='(rust/test "other")\n=> t\n')]
    env = dict(GITHUB_EVENT_NAME="pull_request", JEV_ACTIVE="true", GITHUB_RUN_ATTEMPT="1")

    def plan(self):
        return dict(sha="merge", catalog=active.digest(self.refs), bits="01", seconds=1, cost=0.01)

    def test_bound_to_exact_catalog_and_merge(self):
        plan = self.plan()
        self.assertEqual(active.decision(self.refs, plan, "merge"), self.refs[1:])
        for bad in [dict(bits=x) for x in ("", "0", "00", "01x", "0x")] + [
                dict(sha="other"), dict(catalog="stale")]:
            with self.assertRaises(ValueError):
                active.decision(self.refs, plan | bad, "merge")

    def test_fallback(self):
        with patch("active.lookup", side_effect=TimeoutError) as lookup:
            for overrides in [dict(JEV_ACTIVE="false"), dict(GITHUB_EVENT_NAME="push"),
                              dict(GITHUB_EVENT_NAME="merge_group"), dict(GITHUB_RUN_ATTEMPT="2")]:
                with patch.dict(os.environ, self.env | overrides):
                    self.assertEqual(active.pick(self.refs, "runner", self.cases), (self.refs, {}))
            lookup.assert_not_called()
            with patch.dict(os.environ, self.env):
                self.assertEqual(active.pick(self.refs, "runner", self.cases), (self.refs, {}))

    def test_runner(self):
        with patch.dict(os.environ, self.env), patch("active.lookup", return_value=self.plan()), \
                patch("active.git", return_value="merge"), \
                patch("active.subprocess.check_output", return_value=self.registry) as generate:
            self.assertEqual(active.pick(self.refs, "runner", self.cases)[0], self.refs[1:])
            for bad in ["", self.registry * 2, self.registry.replace('"other"', '"wrong"'),
                        self.registry.replace("native-other", "native-wrong")]:
                generate.return_value = bad
                self.assertEqual(active.pick(self.refs, "runner", self.cases), (self.refs, {}))

    def test_registry_ignores_prose_and_order(self):
        extra = dict(ref="~@/areas/rbel/test-native.rbel.md#native-first",
                     example='(rust/test "first")\n=> t')
        generated = self.registry.replace("other", "first") + "Description.\n" + self.registry
        active.verify_native(self.cases + [extra], generated)

    def test_run_lookup(self):
        run = dict(display_title="Jev requested 42", head_branch="main", event="workflow_run",
                   conclusion="success", id=123)
        jobs = dict(jobs=[dict(name="replay", conclusion="success", id=456)])
        rows = [json.dumps(dict(workflow_runs=[run])), json.dumps(jobs),
                ("2026-12-15T11:35:00Z JEV_PLAN " + json.dumps(self.plan()) + "\n").encode()]
        with patch.dict(os.environ, GITHUB_RUN_ID="42"), patch("active.api", side_effect=rows):
            self.assertEqual(active.lookup(), self.plan())

    def test_legacy_outcomes(self):
        catalog = [dict(ref=self.refs[1], example='(rust/test "a::other")\n=> t\n')]
        self.assertEqual(historical({"old": "ok", "a::other": "FAILED"}, catalog),
                         {self.refs[1]: "FAILED"})
        with self.assertRaises(ValueError):
            historical({"removed": "FAILED"}, catalog)

    def test_pick_with_local_revisions(self):
        run = dict(event="pull_request", path=".github/workflows/rbel-tests.yml",
                   head_repository=dict(full_name=prepare.REPO))
        with tempfile.TemporaryDirectory() as directory, patch("prepare.api", return_value=json.dumps(run)), \
                patch("prepare.candidate", return_value=("HEAD", "HEAD")), \
                patch("sys.argv", ["prepare.py", "--pick", "42", directory]):
            prepare.main()
            self.assertEqual((Path(directory) / "change.diff").read_bytes(), b"")

    def test_selected_execution(self):
        cases = json.dumps(self.cases[::-1]).encode()
        with patch.dict(os.environ, self.env | dict(GITHUB_STEP_SUMMARY="")), \
                patch("active.lookup", return_value=self.plan()), patch("active.git", return_value="merge"), \
                patch("active.subprocess.check_output", side_effect=[cases, self.registry] * 3), \
                patch("active.subprocess.run") as execute, patch("builtins.print"):
            result = execute.return_value
            result.returncode = 0
            result.stdout = f"test {self.refs[1]} ... ok (1ms)\\n"
            self.assertEqual(active.run("runner"), 0)
            self.assertEqual(execute.call_args.args[0], ["runner", "test", self.refs[1]])
            result.stdout = f"test {self.refs[1]} ... FAILED (1ms)\\n"
            self.assertNotEqual(active.run("runner"), 0)
            result.stdout = ""
            with self.assertRaisesRegex(SystemExit, "results differ"):
                active.run("runner")

    def test_main_only_compares_identical_trees(self):
        pr = dict(merged_at="today", number=42, head=dict(sha="head"))
        runs = dict(workflow_runs=[dict(id=3, conclusion="success")])
        current = dict(tree="tree", catalog=active.digest(self.refs), elapsed=10)
        prior = current | dict(bits="01", elapsed=6)
        with patch.dict(os.environ, GITHUB_SHA="main"), patch("active.summary") as report, \
                patch("active.subprocess.check_output", return_value=json.dumps([pr])), \
                patch("active.api", return_value=json.dumps(runs)), patch("active.record", return_value=prior):
            active.compare_main(current, self.refs, set(self.refs))
            report.assert_called_once_with("PR #42 skipped 1 tests. Missed failures: 1. Full minus PR suite time: 4.0s.")
            active.compare_main(current | dict(tree="other"), self.refs, set())
            report.assert_called_with("No matching PR measurement for this main tree.")

    def test_real_catalog(self):
        catalog = candidate_catalog("HEAD")
        self.assertEqual(len(active.references(catalog)), len(catalog))
        self.assertTrue(any(c["name"] == "if-skips-false-branch" for c in catalog))
