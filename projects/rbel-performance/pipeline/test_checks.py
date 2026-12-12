"""Exercise guard failures without building or running the evaluator."""
import errno
import io
import unittest
from unittest.mock import patch

from . import checks


class CheckTests(unittest.TestCase):
    def test_missing_or_ignored_rust_tests(self):
        valid = ("test group::first ... ok\ntest group::second ... ok\n"
                 "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n")
        self.assertEqual(checks.rust_count(valid, {"group": 2}), 2)
        for text in ["", valid.split("\n", 1)[1], valid.replace("second", "first"),
                     valid.replace("0 ignored", "1 ignored"), valid.replace("group", "other")]:
            with self.assertRaises(ValueError):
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
