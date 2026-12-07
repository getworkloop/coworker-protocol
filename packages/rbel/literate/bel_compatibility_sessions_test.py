import unittest
from unittest.mock import Mock

from bel_guide_sessions import PRINTED_RESULTS, PRINTED_SOURCE_VALUES, SYMBOL_PREDICATE_CASE, compare_session_result, transcript_chapter


class SessionCompatibilityTests(unittest.TestCase):
    def test_adjacent_examples_reconstruct_one_published_transcript(self):
        chapter = Mock()
        chapter.read_bytes.return_value = (
            b"```rbel example=joined\n(join 'a\n      'b)\n=>\n(a . b)\n```\n"
            b"```rbel example\n(car 'a)\n>\n```\n```text\nError: example\n```\n"
            b"\n```text\n(foo . bar)\n```\n")
        rows = [
            (2, 2, 'joined', "(join 'a\n      'b)", '(a . b)', 'equal'),
            (8, 8, None, "(car 'a)", None, 'show'),
        ]
        self.assertEqual(transcript_chapter(chapter, rows),
                         "```text\n> (join 'a\n      'b)\n(a . b)\n> (car 'a)\nError: example\n```\n"
                         "\n```text\n(foo . bar)\n```\n")

    def test_sym_requires_the_published_error(self):
        unused = Mock(side_effect=AssertionError('the symbol example has no printed-output check'))
        diagnostic = 'Bel: bc-run: "type-error" (form starts here; site 8)'
        for outcome, phase in [(diagnostic, 'known-difference'), (None, 'source-error'),
                               (False, 'run'), (diagnostic.replace('type-error', 'unbound'), 'run')]:
            with self.subTest(outcome=outcome):
                actual, detail = compare_session_result('example-43', *SYMBOL_PREDICATE_CASE, outcome, unused)
                self.assertEqual(actual, phase)
                if actual == 'known-difference':
                    self.assertEqual(detail['source_diagnostic'], 'type-error')
                else:
                    self.assertTrue(detail)

    def test_while_requires_the_exact_printed_source_output(self):
        expr, expected = PRINTED_RESULTS["while"][:2]
        for guide, source, phase in [(False, None, 'known-difference'), (False, False, 'source-value'),
                                     (False, 'runtime error', 'source-value'), (None, None, 'source-value'),
                                     ('runtime error', None, 'run')]:
            with self.subTest(guide=guide, source=source):
                alternate = Mock(return_value=source)
                actual, detail = compare_session_result('while', expr, expected, guide, alternate)
                self.assertEqual(actual, phase)
                if guide is False:
                    alternate.assert_called_once_with('while')
                else:
                    alternate.assert_not_called()
                if actual == 'known-difference':
                    self.assertEqual(detail['source_value'], PRINTED_SOURCE_VALUES['while'])
                else:
                    self.assertTrue(detail)
