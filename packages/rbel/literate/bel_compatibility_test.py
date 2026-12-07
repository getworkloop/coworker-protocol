"""A change to PG's measured source result must stay visible in either scoring mode."""
from contextlib import redirect_stdout
import importlib.util
import io
import json
from pathlib import Path
import subprocess
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("compatibility", Path(__file__).with_name("verify-bel-compatibility.py"))
compatibility = importlib.util.module_from_spec(spec)
spec.loader.exec_module(compatibility)


class CompatibilityTests(unittest.TestCase):
    def test_truthy_result_requires_the_exact_alternate_value(self):
        expr = r"(digit \a i16)"
        guide = (expr, "t")
        source = (expr, '"a9876543210"')
        match, mismatch = ("run", None), ("compare", "result differed from expected value")
        for guide_result, source_result, known in [
            (mismatch, match, True), (mismatch, mismatch, False), (match, mismatch, False),
        ]:
            with self.subTest(guide_result=guide_result, source_result=source_result):
                failures, differences = compatibility.independent_differences(
                    [guide], {guide: guide_result, source: source_result}, {})
                self.assertEqual(bool(differences), known)
                self.assertEqual(bool(failures), not known)

    def test_only_observed_recurrence_counts_as_the_dyn_difference(self):
        case = (compatibility.DYN_PROMPT, "b")
        recurrence = {"outcome": "recurrence", "function": "append", "arguments": [None, None],
                      "dynamic_binding": ["x", "a"], "continuation_depths": list(range(8, 16))}
        for answer, known in [
            (recurrence, True),
            ({**recurrence, "dynamic_binding": ["x", "b"]}, False),
            ({**recurrence, "continuation_depths": [8] * 8}, False),
            ({**recurrence, "continuation_depths": [8, 9, 10]}, False),
            ({"outcome": "returned", "matched": True}, False),
            ({"outcome": "returned", "matched": False}, False),
        ]:
            completed = subprocess.CompletedProcess([], 0, json.dumps(answer), "")
            with self.subTest(answer=answer), patch.object(subprocess, "run", return_value=completed):
                outcome, evidence = compatibility.observe_recurrence("group.wat", "wat2wasm", 4)
                failures, differences = compatibility.independent_differences([case], {case: outcome}, {case: evidence})
                self.assertEqual(bool(differences), known)
                self.assertEqual(bool(failures), not known)
        with patch.object(subprocess, "run", side_effect=subprocess.TimeoutExpired([], 30)):
            outcome, evidence = compatibility.observe_recurrence("group.wat", "wat2wasm", 4)
            failures, differences = compatibility.independent_differences([case], {case: outcome}, {case: evidence})
            self.assertTrue(failures)
            self.assertFalse(differences)

    def test_summary_keeps_transcript_score_and_source_verdict_separate(self):
        difference = {"prompt": "example", "guide_value": "t", "source_value": "value"}
        result = {"corpus": "all", "guide_prompts": 3, "selected": 2, "attempted": 2, "passed": 1,
                  "guide_source_disagreements": [difference], "failures": [],
                  "full_read": "passed", "full_emit": "passed", "full_assemble": "passed", "full_run": "passed",
                  "sessions": {"passed": 1, "attempted": 1, "skipped": 0},
                  "published_examples": {"passed": 1, "attempted": 1, "skipped": 0}}
        summary = compatibility.compatibility_summary(result)
        self.assertEqual(summary["transcripts"], {"matched": 3, "total": 4, "attempted": 4})
        with redirect_stdout(io.StringIO()):
            self.assertEqual(compatibility.report_outcome(summary, strict_guide=False), 0)
            self.assertEqual(compatibility.report_outcome(summary, strict_guide=True), 1)
            result["sessions"]["failures"] = [{"phase": "source-error", "error": "unexpected result"}]
            summary = compatibility.compatibility_summary(result)
            self.assertEqual(compatibility.report_outcome(summary, strict_guide=False), 1)
            result["sessions"]["failures"] = []
            result["published_examples"]["prompt_count"] = 2
            summary = compatibility.compatibility_summary(result)
            self.assertEqual(summary["transcripts"]["total"], 5)
            self.assertEqual(summary["regressions"][0]["phase"], "coverage")
            self.assertEqual(compatibility.report_outcome(summary, strict_guide=False), 1)


if __name__ == "__main__":
    unittest.main()
