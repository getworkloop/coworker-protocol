"""Exercise guard failures without building or running the evaluator."""
import errno
import io
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from . import checks, common


class CheckTests(unittest.TestCase):
    def test_runner_shares_only_build_images_and_respects_opt_out(self):
        with (tempfile.TemporaryDirectory() as tmp, patch.dict(os.environ),
              patch.object(common.subprocess, "run") as run):
            os.environ.pop("RBEL_IMAGE_CACHE", None)
            series = Path(tmp).absolute()
            for name in ("first", "second"):
                out = series / name
                out.mkdir()
                common.run(out / "build.log", common.BOOTSTRAP / "build.sh", out / "native")
                self.assertEqual(run.call_args.kwargs["env"]["RBEL_IMAGE_CACHE"],
                                 str(series / ".rbel-images"))
            self.assertNotIn("RBEL_IMAGE_CACHE", os.environ)
            common.run(out / "suite.log", common.BOOTSTRAP / "bench.sh")
            self.assertIsNone(run.call_args.kwargs["env"])
            os.environ["RBEL_IMAGE_CACHE"] = ""
            common.run(out / "test.log", common.BOOTSTRAP / "build.sh", out / "tests", "--test")
            self.assertEqual(run.call_args.kwargs["env"]["RBEL_IMAGE_CACHE"], "")

    def test_rust_warning_between_ok_and_newline_stays_in_diagnostics(self):
        with (tempfile.TemporaryDirectory() as tmp, patch.dict(os.environ, {"RUST_TEST_THREADS": "3"}),
              patch.object(checks, "FOCUSED", {"focus": 1}),
              patch.object(checks, "DISABLED", {"disabled": 1})):
            os.environ.pop("RBEL_AOT_DISABLE", None)
            root = Path(tmp)
            tests = root / "test binary"
            tests.write_text("""#!/bin/sh
set -eu
test "$RUST_TEST_THREADS" = 3
if test "$1" = disabled; then test "$RBEL_AOT_DISABLE" = 1; else test -z "${RBEL_AOT_DISABLE-}"; fi
printf 'test group::%s ... ok' "$1"
echo 'warning: with was first assigned in bel.rbel.md:2455' >&2
echo
echo 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 707 filtered out;'
""")
            tests.chmod(0o700)
            self.assertEqual(checks.rust_preflight(root, ["preflight"], tests)["passed"], 1)
            self.assertEqual(checks.rust_checks(tests, root / "rust"), dict(focused=1, disabled=1))
            self.assertNotIn("RBEL_AOT_DISABLE", os.environ)
            for path in (root / "preflight", root / "rust/focus", root / "rust/disabled"):
                self.assertEqual(path.with_suffix(".log").read_text().splitlines()[0],
                                 f"test group::{path.name} ... ok")
                self.assertEqual(path.with_suffix(".err").read_text(),
                                 "warning: with was first assigned in bel.rbel.md:2455\n")

    def test_rust_failure_keeps_both_logs_and_stops(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            tests = root / "test binary"
            tests.write_text("#!/bin/sh\necho 'test target ... FAILED'\necho 'panic' >&2\nexit 101\n")
            tests.chmod(0o700)
            with self.assertRaises(subprocess.CalledProcessError):
                checks.rust_preflight(root, ["target"], tests)
            self.assertIn("FAILED", (root / "preflight.log").read_text())
            self.assertIn("panic", (root / "preflight.err").read_text())
            self.assertFalse((root / "preflight.json").exists())

    def test_targeted_tests_reject_missing_filter_or_option(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            tests = root / "test binary"
            tests.write_text("#!/bin/sh\necho 'test group::present ... ok'\n"
                             "echo 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured;'\n")
            tests.chmod(0o700)
            with self.assertRaisesRegex(ValueError, "test names"):
                checks.rust_preflight(root, ["--skip"], tests)
            with self.assertRaisesRegex(ValueError, "Missing tests for missing"):
                checks.rust_preflight(root, ["present", "missing"], tests)
            self.assertFalse((root / "preflight.json").exists())
            fresh = root / "pass"
            fresh.mkdir()
            result = checks.rust_preflight(fresh, ["group::present"], tests)
            self.assertEqual(result["passed"], 1)
            self.assertFalse((fresh / "local.json").exists())

    def test_missing_or_ignored_rust_tests(self):
        valid = ("test group::first ... ok\ntest group::second ... ok\n"
                 "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n")
        self.assertEqual(checks.rust_count(valid, {"group": 2}), 2)
        for text in ["", valid.split("\n", 1)[1], valid.replace("second", "first"),
                     valid.replace("0 failed", "1 failed"), valid.replace("ok\n", "okwarning:\n"),
                     valid.split("\n", 1)[1].replace("2 passed", "1 passed").replace("0 filtered", "1 filtered"),
                     valid.replace("0 ignored", "1 ignored"), valid.replace("group", "other")]:
            with self.subTest(text=text), self.assertRaises(ValueError):
                checks.rust_count(text, {"group": 2})

    def test_checked_examples_require_each_expected_id(self):
        doc = "```rbel id=x example\n```rbel example id=y calls=5\n"
        checks.check_examples(doc, "x 1\ny 2\n", 2)
        for text in ["x 1\n", "x 1\nx 1\n", "x 1\nz 2\n", "x 1\ny nan\n"]:
            with self.assertRaises(ValueError):
                checks.check_examples(doc, text, 2)

    def test_cli_checks_exact_expressions_and_values(self):
        first = '{"expression":"a","output":"one"}\n'
        valid = first + '{"expression":"b","output":"two"}\n'
        self.assertEqual(checks.check_parity(valid, valid, 2), 2)
        for text in [first, first * 2, valid.replace("two", "two!"), valid.replace('"b"', '"c"')]:
            with self.assertRaises(ValueError):
                checks.check_parity(text, valid, 2)

    def test_terminal_requires_exactly_one_rendered_result(self):
        for answer in ["=> t extra", "=> true", "err> bad\n=> t", "=> t\n=> t", ""]:
            with self.assertRaises(ValueError):
                checks.check_rendered(answer + "\nrbel example> ", "=> t")

    @patch.object(checks.select, "select", return_value=([3], [], []))
    @patch.object(checks.os, "read")
    def test_terminal_split_prompt_and_eof_drain(self, read, _select):
        prompt = [b"?> \r\x1b[2K=> t\r\n\r\x1b[2Krbel ", b"example> "]
        end = [b"\r\n\x1b[?2004l", b"\x1b[>4m"]
        read.side_effect = [*prompt, *end, OSError(errno.EIO, "closed"), b""]
        log = io.BytesIO()
        checks.check_rendered(checks.read_terminal(3, log), "=> t")
        self.assertEqual(checks.read_terminal(3, log, drain=True), "\n")
        self.assertEqual(log.getvalue(), b"".join(prompt + end))
        with self.assertRaisesRegex(ValueError, "before a complete prompt"):
            checks.read_terminal(3, log)
