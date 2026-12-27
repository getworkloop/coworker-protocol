import json
from pathlib import Path
import unittest
import os
from unittest.mock import patch

import active
import checks

from checks import evaluate


def catalog():
    workflow = Path(__file__).resolve().parents[2] / ".github/workflows/jev-shadow.yml"
    line, = [line for line in workflow.read_text().splitlines()
             if line.strip().startswith('"CHECK_CATALOG":')]
    return json.loads(json.loads(line.split(": ", 1)[1]))


def skip(payload):
    return {"answers": {k: {"type": "choice", "choice": "skip"}
                        for k in payload["questions"]}, "usage": {"cost": 0.01}}


class Checks(unittest.TestCase):
    def test_dependencies_and_uncertainty(self):
        def decide(payload):
            reply = skip(payload)
            for k, question in payload["questions"].items():
                if any(key in question["instructions"] for key in ("suite:", "loader:")):
                    reply["answers"][k]["choice"] = "uncertain"
            return reply
        result = evaluate(catalog(), "diff", [], decide)
        self.assertEqual(result["selected"], ["config", "default", "integrity", "loader",
                                              "native-build", "suite", "website"])
        self.assertEqual(result["cost"], 0.01)

    def test_outcomes_only_used_after_prediction(self):
        jobs = [{"steps": [dict(name=name, conclusion="failure",
                                started_at="2026-01-01T00:00:00Z", completed_at="2026-01-01T00:00:10Z")
                           for name in ("Check compiler fingerprint", "Run RBel tests",
                                        "New step", "Check results")]}]
        calls = []
        def decide(payload):
            calls.append(payload)
            return skip(payload)
        result = evaluate(catalog(), "diff", jobs, decide)
        evaluate(catalog(), "diff", [], decide)
        self.assertEqual(calls[0], calls[1])
        self.assertEqual(result["missed"], ["suite"])
        self.assertEqual(result["unmapped_failures"], 1)
        self.assertEqual(result["omitted_step_seconds"], 10)
        self.assertIn("website", result["unobserved"])

    def test_fallback_is_unscored(self):
        for send in (None, lambda payload: {"answers": {}}):
            result = evaluate(catalog(), "diff", [], send)
            self.assertIsNone(result["missed"])
            self.assertEqual(result["skipped"], [])
            self.assertTrue(result["fallback"])


class Execution(unittest.TestCase):
    def setUp(self):
        self.rows = catalog()
        self.plan = dict(evaluate(self.rows, "diff", [], skip), sha="merge",
                         catalog=active.digest(self.rows))

    def test_refuse_incomplete_stale_or_fallback(self):
        for change in [dict(sha="other"), dict(catalog="old"), dict(requests=0),
                       dict(fallback="offline"), dict(skipped=[]), dict(selected=[])]:
            with self.assertRaises(ValueError):
                checks.validate(self.rows, self.plan | change, "merge")

    def test_refuse_missing_dependencies_and_mandatory_checks(self):
        for key in ("suite", "cloudflare", "loader", "config", "integrity", "default"):
            plan = self.plan.copy()
            plan["selected"] = sorted(set(plan["selected"]) ^ {key})
            plan["skipped"] = sorted(set(plan["skipped"]) ^ {key})
            with self.assertRaises(ValueError):
                checks.validate(self.rows, plan, "merge")

    def test_apply_scope(self):
        env = dict(GITHUB_EVENT_NAME="pull_request", GITHUB_RUN_ATTEMPT="1", GITHUB_SHA="merge")
        with patch.dict(os.environ, env), patch("active.lookup", return_value=self.plan), \
                patch("active.git") as git:
            for path, expected in [("README.md", set(self.plan["skipped"])),
                                   ("areas/rbel/test-native.rbel.md", set(self.plan["skipped"]) - {"native-build", "suite"}),
                                   ("config/ci.rbel.md", set()), (".github/workflows/x.yml", set()),
                                   ("coworkers/test-selection/active.py", set())]:
                git.side_effect = ["merge base head", path]
                self.assertEqual(checks.resolve(self.rows), expected)
            with patch.dict(os.environ, GITHUB_EVENT_NAME="push"):
                self.assertEqual(checks.resolve(self.rows), set())
            with patch.dict(os.environ, GITHUB_RUN_ATTEMPT="2"):
                self.assertEqual(checks.resolve(self.rows), set())

    def test_workflow_coverage(self):
        text = (Path(__file__).resolve().parents[2] / ".github/workflows/rbel-tests.yml").read_text()
        from feedback import CONSUMERS
        self.assertEqual(text.count('"id": "plan"'), len(CONSUMERS))
        for key, _, policy, *steps in self.rows:
            count = 0 if policy == "always" else len(steps) - int("Run native tests" in steps)
            # The harness upload and retry build must follow selection too.
            if key in ("native-build", "suite"):
                count += 1
            self.assertEqual(text.count("steps.plan.outputs." + key + " != 'skip'"), count)
