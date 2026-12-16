import json
import unittest
from unittest.mock import patch

import feedback as f
from test_checks import catalog


def step(name, conclusion):
    return dict(name=name, conclusion=conclusion)


def run(i):
    return dict(id=i, run_attempt=1, created_at="2026-12-16T11:30:00Z")


def jobs(minutes):
    data = {f.NAMES[key]: dict(steps=[step("Select PR checks", "success")])
            for key in f.CONSUMERS}
    data[f.NAMES["native-tests"]] = dict(conclusion="success", completed_at=f"2026-12-16T11:{30+minutes}:00Z", steps=[])
    data[f.NAMES["native-suite"]]["steps"].append(step("Run RBel tests", "skipped"))
    return data


class Feedback(unittest.TestCase):
    def setUp(self):
        self.rows = catalog()
        self.row = dict(mode="prediction", tree="same", catalog=f.digest(self.rows), skipped=["suite", "loader"])
        self.pr = f.observe(run(1), jobs(4), self.rows, lambda _: self.row)

    def test_actual_skip_and_missed_failure(self):
        self.assertEqual(self.pr["skipped"], ["suite"])
        main = jobs(9)
        main[f.NAMES["native-suite"]]["steps"][-1]["conclusion"] = "failure"
        main[f.NAMES["native-tests"]]["conclusion"] = "failure"
        result = f.compare(self.pr, run(2), main, self.rows, "same")
        self.assertEqual(result["missed"], ["suite"])
        self.assertIsNone(result["gate_delta_seconds"])

    def test_negative_delta_and_unobserved(self):
        result = f.compare(self.pr, run(2), jobs(3), self.rows, "same")
        self.assertEqual(result["unverified"], ["suite"])
        self.assertEqual(result["gate_delta_seconds"], -60)
        with self.assertRaises(ValueError):
            f.compare(self.pr, run(2), jobs(3), self.rows, "other")

    def test_fallback_is_distinct_from_policy_and_missing_logs(self):
        for mode in ("fallback", "policy"):
            row = f.observe(run(1), jobs(5), self.rows, lambda _: self.row | dict(mode=mode))
            self.assertEqual(row["status"], mode)
            self.assertEqual(row["skipped"], [])
        bad = f.observe(run(1), jobs(5), self.rows, lambda _: self.row | dict(catalog="stale"))
        self.assertIsNone(bad["tree"])
        self.assertEqual(bad["status"], "unknown")

    def test_prerequisite_failure(self):
        data = jobs(4)
        data[f.NAMES["native-suite"]]["steps"].insert(1, step("Build", "failure"))
        self.assertEqual(f.observe(run(1), data, self.rows, lambda _: self.row)["skipped"], [])

    def test_matching_merge(self):
        main = run(2) | dict(event="push", head_sha="abc")
        pr = run(1) | dict(head_sha="head", head_repository=dict(full_name=f.REPO), status="completed")
        merged = dict(merged_at="now", merge_commit_sha="abc", number=42, head=dict(sha="head"))
        with patch("feedback.repo", side_effect=[[merged], dict(tree=dict(sha="same"))]), \
                patch("feedback.api", return_value=json.dumps(dict(workflow_runs=[pr]))), \
                patch("feedback.jobs_for", side_effect=[jobs(7), jobs(4)]), \
                patch("feedback.observe", return_value=self.pr):
            result = f.report(main, self.rows)
        self.assertEqual(result["pr"], 42)
        self.assertEqual(result["gate_delta_seconds"], 180)

    def test_recent_excludes_ineligible_runs_and_duplicates(self):
        records = [dict(pr_run=i, status=s) for i, s in enumerate(
            ("fallback", "partial_fallback", "selective", "all_selected", "unknown", "policy"))]
        records += [records[0], dict(main_run=10)]
        runs = [dict(id=i, display_title="Jev completed 1", conclusion="success")
                for i in range(len(records))]
        with patch("feedback.api", return_value=json.dumps(dict(workflow_runs=runs))), \
                patch("feedback.record", side_effect=records), patch("builtins.print") as output:
            f.recent()
        result = json.loads(output.call_args.args[0])
        self.assertEqual(result["pr_runs"], 6)
        self.assertEqual(result["full_fallback_rate"], 0.25)
