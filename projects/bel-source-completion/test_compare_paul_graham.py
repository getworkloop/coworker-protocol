import importlib.util
import unittest
from pathlib import Path

PATH = Path(__file__).with_name('compare-paul-graham.py')
spec = importlib.util.spec_from_file_location('compare_paul_graham', PATH)
audit = importlib.util.module_from_spec(spec)
spec.loader.exec_module(audit)


class OriginalBelComparison(unittest.TestCase):
    def test_reader_syntax_and_surrounding_comments(self):
        original = "(def a (x) (list '[x] \\; \";\"))"
        document = "```rbel code bootstrap\n; explanation\n(def a (x) (list '[x] \\; \";\"))\n```\n"
        total, missing = audit.compare(original, document)
        self.assertEqual((total, missing), (1, []))

    def test_internal_whitespace_and_comments_are_preserved(self):
        original = '(def a (x) ; original\n  x)'
        document = '```rbel code\n(def a (x) ; changed\n  x)\n```\n'
        self.assertEqual(len(audit.compare(original, document)[1]), 1)

    def test_forms_may_be_reordered(self):
        original = '(def a () 1)\n(def b () 2)'
        document = '```rbel code\n(def b () 2)\n(def a () 1)\n```\n'
        self.assertEqual(audit.compare(original, document), (2, []))

    def test_repeated_form_must_appear_each_time(self):
        original = '(def a () 1)\n(def a () 1)'
        document = '```rbel code\n(def a () 1)\n```\n'
        self.assertEqual(len(audit.compare(original, document)[1]), 1)

    def test_changed_body_is_reported(self):
        original = '(def a (x) (car x))'
        document = '```rbel code\n(def a (x) (cdr x))\n```\n'
        total, missing = audit.compare(original, document)
        self.assertEqual(total, 1)
        self.assertEqual(len(missing), 1)

    def test_illustrative_fence_does_not_count_as_code(self):
        original = '(def a (x) x)'
        document = '```text\n(def a (x) x)\n```\n'
        self.assertEqual(len(audit.compare(original, document)[1]), 1)


if __name__ == '__main__':
    unittest.main()
