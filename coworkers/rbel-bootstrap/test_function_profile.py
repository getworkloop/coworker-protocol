#!/usr/bin/env python3
"""Exercise function profiling against a built RBel runtime.

Set RBEL_PROFILE_TEST_BINARY to the optimized executable under test.
"""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = ROOT / "areas/rbel/function-profile-check.rbel.md"
CODEX_FIXTURE = ROOT / "areas/cwr/adapters/codex-function-trace-check.rbel.md"
BINARY = os.environ.get("RBEL_PROFILE_TEST_BINARY")


@unittest.skipUnless(BINARY, "set RBEL_PROFILE_TEST_BINARY to the built runtime")
class FunctionProfile(unittest.TestCase):
    def invoke(self, path, names, expression, fixture=FIXTURE):
        env = dict(os.environ, RBEL_FUNCTION_PROFILE=str(path), RBEL_PROFILE_NAMES=names)
        return subprocess.run([BINARY, "--eval-with", str(fixture), expression],
                              cwd=ROOT, env=env, text=True, capture_output=True, timeout=60)

    def profile(self, names, expression, expected, fixture=FIXTURE):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "profile.tsv"
            result = self.invoke(path, names, expression, fixture)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(result.stdout.strip(), expected)
            rows = path.read_text().splitlines()
            self.assertEqual(path.stat().st_mode & 0o777, 0o600)
            endings = [line.split("\t") for line in rows if line.startswith("evaluation\t") and "\tend\t" in line]
            self.assertTrue(endings)
            end = endings[-1]
            functions = {row[2]: tuple(map(int, row[3:])) for line in rows
                         if (row := line.split("\t"))[0] == "function" and row[1] == end[1]}
            return "\t".join(end), functions, "\n".join(rows)

    def test_nested_and_recursive_calls(self):
        end, functions, rows = self.profile("trace-check/outer,trace-check/inner", "(trace-check/outer)", "((one) (two))")
        self.assertIn("inconsistent=false", end)
        self.assertEqual(functions["trace-check/outer"][:2], (1, 1))
        self.assertEqual(functions["trace-check/inner"][:2], (2, 2))
        self.assertNotIn("synthetic-failure", rows)
        end, functions, _ = self.profile("trace-check/descend", "(trace-check/descend 3)", "done")
        self.assertIn("inconsistent=false", end)
        self.assertEqual(functions["trace-check/descend"][:2], (4, 4))

    def test_caught_error_is_marked_incomplete(self):
        end, functions, rows = self.profile("trace-check/fail", "(bel/onerr (quote caught) (trace-check/fail))", "caught")
        self.assertIn("pending=1", end)
        self.assertIn("inconsistent=true", end)
        self.assertEqual(functions["trace-check/fail"][:2], (1, 0))
        self.assertNotIn("synthetic-failure", rows)

    def test_selected_function_used_as_callback(self):
        end, functions, _ = self.profile("trace-check/inner", "(bel/map trace-check/inner (quote (one two)))", "((one) (two))")
        self.assertIn("inconsistent=false", end)
        self.assertEqual(functions["trace-check/inner"][:2], (2, 2))
        end, functions, _ = self.profile("trace-check/inner", "(bel/map trace-check/forward (quote (one two)))", "((one) (two))")
        self.assertIn("inconsistent=false", end)
        self.assertEqual(functions["trace-check/inner"][:2], (2, 2))

    def test_decimal_comparison_keeps_nested_profile_visible(self):
        expression = '(< (rbel/decimal/from-text "0.25") (rbel/decimal/from-text "0.5"))'
        end, functions, _ = self.profile("bel/bin<", expression, "t")
        self.assertIn("inconsistent=false", end)
        self.assertEqual(functions["bel/bin<"][:2], (1, 1))

    def test_existing_output_is_preserved(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "profile.tsv"
            path.write_text("keep")
            result = self.invoke(path, "trace-check/inner", "(trace-check/inner (quote x))")
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(path.read_text(), "keep")

    def test_rejects_invalid_labels(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "profile.tsv"
            result = self.invoke(path, "trace-check/inner\nmessage", "(trace-check/inner (quote x))")
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("function profile names", result.stderr)
            self.assertFalse(path.exists())

    def test_requires_names_when_profiling(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "profile.tsv"
            env = dict(os.environ, RBEL_FUNCTION_PROFILE=str(path))
            env.pop("RBEL_PROFILE_NAMES", None)
            result = subprocess.run([BINARY, "--eval", "t"], cwd=ROOT, env=env,
                                    text=True, capture_output=True, timeout=60)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("RBEL_PROFILE_NAMES is required", result.stderr)
            self.assertFalse(path.exists())

    def test_multiple_evaluations_share_one_file(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "profile.tsv"
            env = dict(os.environ, RBEL_FUNCTION_PROFILE=str(path), RBEL_PROFILE_NAMES="trace-check/inner")
            result = subprocess.run([BINARY, "--eval-with", str(FIXTURE),
                                     "(trace-check/inner (quote first))", "(trace-check/inner (quote second))"],
                                    cwd=ROOT, env=env, text=True, capture_output=True, timeout=60)
            self.assertEqual(result.returncode, 0, result.stderr)
            rows = [line.split("\t") for line in path.read_text().splitlines() if line.startswith("function\t")]
            self.assertEqual(len(rows), 2)
            self.assertNotEqual(rows[0][1], rows[1][1])

    def test_host_json_does_not_run_the_rbel_reader(self):
        _, functions, _ = self.profile("json/decode,std/json/reader/node",
                                       "(trace-check/decode)", "trace-check-ok", CODEX_FIXTURE)
        self.assertEqual(functions["json/decode"][:2], (1, 1))
        self.assertEqual(functions.get("std/json/reader/node", (0, 0))[:2], (0, 0))

    def test_synthetic_codex_response(self):
        names = "std/json/decode,std/json/reader/node,std/json/reader/node-value,std/json/reader/check-schema,record/get"
        end, functions, rows = self.profile(names, "(trace-check/decode slow-json/decode)", "trace-check-ok", CODEX_FIXTURE)
        self.assertIn("inconsistent=false", end)
        self.assertEqual(functions["std/json/decode"][:2], (1, 1))
        self.assertEqual(functions["std/json/reader/node"][:2], (5, 5))
        self.assertNotIn("userAgent", rows)
        self.assertNotIn("synthetic", rows)


if __name__ == "__main__":
    unittest.main()
