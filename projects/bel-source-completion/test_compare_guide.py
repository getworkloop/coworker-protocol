import hashlib
import importlib.util
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location('guide', Path(__file__).with_name('check-paul-graham-guide.py'))
guide = importlib.util.module_from_spec(spec)
spec.loader.exec_module(guide)


class GuideComparison(unittest.TestCase):
    def test_presentation_rejects_inserted_text(self):
        document = 'Before.\nAfter.'
        digest = hashlib.sha256('\0'.join(guide.normalize(document, document=True)).encode()).hexdigest()
        guide.check_presentation(document, digest)
        with self.assertRaisesRegex(ValueError, 'presentation changed'):
            guide.check_presentation('Before. Extra text.\nAfter.', digest)

    def test_moved_section_and_added_code(self):
        guide.check('Before.\n\n' + guide.MOVED + '\n\nAfter.',
                    guide.MOVED + '\n\nBefore.\n```rbel code\n(def extra () 1)\n```\nAfter.')

    def test_missing_text_fails(self):
        with self.assertRaisesRegex(ValueError, 'missing or out of order'):
            guide.check('Before.\n' + guide.MOVED + '\nA distinctive ending.',
                        guide.MOVED + '\nBefore. A ending.')

    def test_changed_punctuation_fails(self):
        with self.assertRaisesRegex(ValueError, 'missing or out of order'):
            guide.check('Before!\n' + guide.MOVED, guide.MOVED + '\nBefore.')


if __name__ == '__main__':
    unittest.main()
