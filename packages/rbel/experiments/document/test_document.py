from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

from document import PACKAGE, to_markdown, to_raw

HERE = Path(__file__).resolve().parent


def check_file(path):
    return subprocess.check_output(
        [sys.executable, HERE / 'document.py', 'check', path],
        stderr=subprocess.STDOUT, text=True)


class DocumentTest(unittest.TestCase):
    def test_source_spelling(self):
        md = ('# Heading\r\n\r\n<!-- keep -->\r\n\ttext 🦉\r\n'
              '~~~~text\r\n# literal\r\n```rbel code\r\n~~~~\r\n'
              '```rbel code\r\n;| a code comment\r\n'
              '(def f () t)\r\n```\r\nlast paragraph')
        self.assertEqual(to_markdown(to_raw(md)), md)
        for raw in ['', '(def f () t)', ';| ordinary comment\r\n(def f () "```")\r\n']:
            self.assertEqual(to_raw(to_markdown(raw)), raw)

    def test_computed_paragraph_source(self):
        for chapter in [
            "```bel paragraph\n(paragraph (review-guidance))\n```\n",
            "~~~~bel paragraph\r\n; evaluated when requested\r\n"
            "(paragraph (if t \"first\" \"second\"))\r\n~~~~",
        ]:
            self.assertEqual(to_markdown(to_raw(chapter)), chapter)

        raw = '(def document () (document-blocks (paragraph "# Heading-like text")))'
        chapter = to_markdown(raw)
        self.assertIn('(paragraph "# Heading-like text")', chapter)
        self.assertEqual(to_markdown(to_raw(chapter)), chapter)

    def test_native_raw_entry(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            shutil.copy(HERE / 'references.rbel', root)
            raw = root / 'coworker.rbel'
            raw.write_text((HERE / raw.name).read_text().replace(
                '(def review-guidance () "Explain what the author can do next.")',
                '(def review-guidance () "Suggest one next step.")'))
            binary = root / 'review'
            subprocess.run([PACKAGE / 'target/rbel-command/bin/rbel', 'build', raw,
                            '-o', binary], check=True, capture_output=True)
            self.assertEqual(subprocess.check_output([binary], input=b'review'),
                             b'Read the change and its tests.\n\nSuggest one next step.')
            with self.assertRaises(subprocess.CalledProcessError):
                check_file(raw)  # The old expected prompt must fail.

    def test_multiple_code_blocks(self):
        chapter = ('```rbel code\n(def echo (x) x)\n```\n\n'
                   '```rbel code\n; end code block\n\n(def f () t)\n```\n')
        self.assertEqual(to_markdown(to_raw(chapter)), chapter)

    def test_module_example(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            shutil.copy(HERE / 'references.rbel', root)
            chapter = PACKAGE / 'literate/module-example.rbel.md'
            shutil.copytree(chapter.parent / 'modules-demo', root / 'modules-demo')
            raw = root / 'module-example.rbel'
            raw.write_text(to_raw(chapter.read_text()))
            self.assertIn('checked 3 examples', check_file(raw))
            self.assertEqual(to_markdown(raw.read_text()).encode(), chapter.read_bytes())
            edited = raw.read_text().replace('Building it creates', 'Compiling it creates')
            self.assertEqual(to_markdown(edited), chapter.read_text().replace(
                'Building it creates', 'Compiling it creates'))

    def test_prompt_in_both_formats(self):
        md = HERE / 'coworker.rbel.md'
        raw = HERE / 'coworker.rbel'
        self.assertEqual(to_raw(md.read_text()), raw.read_text())
        self.assertEqual(to_markdown(raw.read_text()), md.read_text())
        for source in [raw, md]:
            self.assertIn('checked 2 examples', check_file(source))


if __name__ == '__main__':
    unittest.main()
