"""Run with python3 config/test_ci.py after building the standard CLI."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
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

    def invoke(self, *args, status=0):
        result = subprocess.run([BINARY, *args], cwd=self.root, capture_output=True, text=True, timeout=10)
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
        before = stale.stat().st_mtime_ns
        for args in [("--check",), ("--unknown",), ("--check", "--unknown"), ("--check", ""), ("",)]:
            failure = self.invoke(document, *args, status=1)
            self.assertIn("Stale:" if args == ("--check",) else "Usage:", failure.stderr)
            self.assertEqual(stale.read_bytes(), b"stale")
            self.assertEqual(stale.stat().st_mtime_ns, before)
            self.assertFalse(missing.exists())
        self.invoke(document)
        self.invoke(document, "--check")


if __name__ == "__main__":
    unittest.main()
