"""Run with python3 config/test_ci.py after building the standard CLI."""
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

if __package__:
    from . import render_ci
else:
    import render_ci

ROOT = Path(__file__).resolve().parents[1]
BINARY = Path(os.environ.get("RBEL_TEST_BINARY", ROOT / "tmp/rbel")).resolve()
OUTPUTS = (Path("infra/github/ci.json"), Path(".github/workflows/rbel-tests.yml"))


class DocumentArguments(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.binary = self.root / "CLI with spaces"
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

    def test_python_entry_point(self):
        shutil.copytree(ROOT / "config", self.root / "config")

        def run(*args):
            return subprocess.run([sys.executable, "config/ci.py", *args], cwd=self.root,
                                  capture_output=True, text=True, timeout=10)

        self.assertEqual(run("--help").returncode, 0)
        for args in [(BINARY, "--check"), ("--check", BINARY)]:
            result = run(*args)
            self.assertEqual(result.returncode, 1, result.stderr)
            self.assertIn("Stale:", result.stderr)
        self.assertEqual(run(BINARY, "--che").returncode, 2)
        for path in OUTPUTS:
            self.assertFalse((self.root / path).exists())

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
            document.write_text(source.replace(old, new))
            for args in [(), ("--check",)]:
                with self.subTest(value=new, args=args):
                    result = self.invoke("config/ci.rbel.md", *args, status=1)
                    self.assertEqual(result.stdout, "")
                    self.assertIn("config/ci.rbel.md", result.stderr)
                    for message in expected:
                        self.assertIn(message, result.stderr)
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

    def test_failed_second_replace(self):
        self.prepare_ci()
        replace = Path.replace

        def fail_second(path, target):
            if target == self.root / OUTPUTS[1]:
                raise OSError("second output unavailable")
            return replace(path, target)

        for missing in [False, True]:
            if missing:
                (self.root / OUTPUTS[0]).unlink()
            before = self.snapshot()
            with patch.object(render_ci, "ROOT", self.root), patch.object(Path, "replace", fail_second):
                with self.assertRaisesRegex(OSError, "second output"):
                    render_ci.generate({str(path): b"new" for path in OUTPUTS})
            self.assertEqual(self.snapshot(), before)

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
