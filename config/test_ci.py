"""Run with python3 config/test_ci.py after building the CLI with --no-pgo."""
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
BINARY = Path(os.environ.get("RBEL_TEST_BINARY", ROOT / "tmp/rbel")).resolve()
OUTPUTS = (Path("infra/github/ci.json"), Path(".github/workflows/rbel-tests.yml"))


class DocumentArguments(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.binary = self.root / "Randall's CLI with spaces"
        self.binary.symlink_to(BINARY)

    def invoke(self, *args, status=0):
        result = subprocess.run([self.binary, *args], cwd=self.root, capture_output=True, text=True, timeout=10)
        self.assertEqual(result.returncode, status, result.stderr)
        return result

    def test_arguments(self):
        path = self.root / "args.rbel.md"
        path.write_text('''```rbel code
rbel/args
(= rbel/args '("--check" "" "two words"))
```
''')
        self.assertEqual(self.invoke(path).stdout, "nil\nnil\n")
        self.assertEqual(self.invoke(path, "--check", "", "two words").stdout,
                         '("--check" nil "two words")\nt\n')

    def prepare_ci(self):
        shutil.copytree(ROOT / "config", self.root / "config")
        for path in OUTPUTS:
            target = self.root / path
            target.parent.mkdir(parents=True)
            target.write_bytes(b"local edits")
        return self.root / "config/ci.rbel.md"

    def snapshot(self):
        def state(path):
            if not path.exists():
                return None
            stat = path.stat()
            return path.read_bytes(), stat.st_ino, stat.st_mtime_ns
        return [state(self.root / path) for path in OUTPUTS]

    def test_output_validation(self):
        document = self.prepare_ci()
        before = self.snapshot()
        pair = '("infra/github/ci.json" "updated")'
        for outputs, expected in [
            ('()', "Expected a list of output files"),
            (f'({pair} ("missing text"))', "Expected a nonempty output path and text"),
            (f'({pair} {pair})', "Duplicate output path: infra/github/ci.json"),
        ]:
            document.write_text(f"""```rbel code
(set generator (load "generate.rbel.md"))
(set result (config/run "config/ci.rbel.md" (fn () '{outputs})))
```
""")
            for args in [(), ("--check",)]:
                with self.subTest(outputs=outputs, args=args):
                    failure = self.invoke("config/ci.rbel.md", *args, status=1)
                    self.assertIn(expected, failure.stderr)
                    self.assertEqual(self.snapshot(), before)

    def test_invalid_configuration(self):
        document = self.prepare_ci()
        source = document.read_text()
        before = self.snapshot()
        for old, new, expected in [
            ('"native-tests"', '"bad id"', ("Invalid job ID 'bad id'", "Missing job ID 'native-tests'")),
            ('"native-tests"', '""', ("Invalid job ID ''",)),
            ('"native-tests"', '"workflow"', ("Invalid job ID 'workflow'",)),
            ('"native-tests"', '42', ("Invalid job ID", "42")),
            ('"native-tests"', '"terraform"', ("Duplicate job ID: terraform",)),
            ('"Bel reference behavior"', '', ("Invalid job name", "reference-behavior")),
            ('"Bel reference behavior"', '"one" "two"', ("Invalid job name", "reference-behavior")),
            ('"Bel reference behavior"', '42', ("Invalid job name", "reference-behavior")),
            ('"Bel reference behavior"', '"   "', ("Invalid job name", "reference-behavior", "'   '")),
            ('"Bel reference behavior"', '"${{ x }}"', ("Invalid job name", "reference-behavior")),
            ('"Bel reference behavior"', '"GitHub Terraform configuration"',
             ("Duplicate job name", "GitHub Terraform configuration", "terraform", "reference-behavior")),
        ]:
            document.write_text(source.replace(old, new, 1))
            for args in [(), ("--check",)]:
                with self.subTest(value=new, args=args):
                    result = self.invoke("config/ci.rbel.md", *args, status=1)
                    self.assertEqual(result.stdout, "")
                    self.assertIn("config/ci.rbel.md", result.stderr)
                    for message in expected:
                        self.assertIn(message, result.stderr)
                    self.assertEqual(self.snapshot(), before)

    def test_unicode_names(self):
        document = self.prepare_ci()
        label = "Cafe\u0301 ✈️"
        document.write_text(document.read_text().replace("Bel reference behavior", label))
        self.invoke("config/ci.rbel.md")
        for path in OUTPUTS:
            self.assertIn(label, (self.root / path).read_text())

    def test_required_job_cannot_be_renamed_in_both_tables(self):
        document = self.prepare_ci()
        document.write_text(document.read_text().replace('"native-tests"', '"renamed"', 2))
        before = self.snapshot()
        failure = self.invoke("config/ci.rbel.md", status=1)
        self.assertIn("Missing job ID 'native-tests'", failure.stderr)
        self.assertEqual(self.snapshot(), before)

    def test_unwritable_destination(self):
        self.prepare_ci()
        first, second = (self.root / path for path in OUTPUTS)
        second.unlink()
        second.mkdir()
        result = self.invoke("config/ci.rbel.md", status=1)
        self.assertIn(str(OUTPUTS[1]), result.stderr)
        self.assertEqual(first.read_bytes(), b"local edits")
        self.assertTrue(second.is_dir())

    def test_symlink_destination(self):
        self.prepare_ci()
        first, second = (self.root / path for path in OUTPUTS)
        second.unlink()
        second.symlink_to(first)
        before = self.snapshot()
        for args in [(), ("--check",)]:
            result = self.invoke("config/ci.rbel.md", *args, status=1)
            self.assertIn(str(OUTPUTS[1]), result.stderr)
            self.assertTrue(second.is_symlink())
            self.assertEqual(self.snapshot(), before)

    def test_wrangler(self):
        shutil.copytree(ROOT / "config", self.root / "config")
        document = "config/wrangler.rbel.md"
        path = Path("experiments/async-host/wrangler.toml")
        target = self.root / path
        target.parent.mkdir(parents=True)
        target.write_bytes(b"local edits")
        stale = self.invoke(document, "--check", status=1)
        self.assertIn(f"Stale: {path}", stale.stderr)
        self.assertIn(document, stale.stderr)
        self.assertEqual(target.read_bytes(), b"local edits")
        self.assertEqual(self.invoke(document).stdout, "")
        self.assertEqual(target.read_bytes(), (ROOT / path).read_bytes())
        self.assertEqual(self.invoke(document, "--check").stdout, "")

    def test_ci(self):
        shutil.copytree(ROOT / "config", self.root / "config")
        for path in OUTPUTS:
            (self.root / path).parent.mkdir(parents=True)
        document = "config/ci.rbel.md"
        self.invoke(document)
        for path in OUTPUTS:
            self.assertEqual((self.root / path).read_bytes(), (ROOT / path).read_bytes())
        self.invoke(document, "--check")
        stale, missing = (self.root / path for path in OUTPUTS)
        stale.write_bytes(b"stale")
        missing.unlink()
        before = self.snapshot()
        for args in [("--check",), ("--unknown",), ("--check", "--unknown"), ("--check", ""), ("",)]:
            failure = self.invoke(document, *args, status=1)
            self.assertIn("Stale:" if args == ("--check",) else "Usage:", failure.stderr)
            self.assertEqual(failure.stdout, "")
            if args == ("--check",):
                self.assertIn("Stale: " + ", ".join(map(str, OUTPUTS)), failure.stderr)
                command = failure.stderr.split("Regenerate from the repository root: ")[1].splitlines()[0]
                self.assertEqual(shlex.split(command), [str(self.binary), document])
            self.assertEqual(self.snapshot(), before)
        subprocess.run(shlex.split(command), cwd=self.root, check=True, timeout=10)
        self.assertEqual(self.invoke(document, "--check").stderr, "")
        for path in OUTPUTS:
            self.assertEqual((self.root / path).read_bytes(), (ROOT / path).read_bytes())


if __name__ == "__main__":
    unittest.main()
