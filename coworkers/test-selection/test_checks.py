import json
from pathlib import Path
import unittest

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
