"""Exercise the built host against isolated local projects."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
CWR = ROOT / "coworkers/bin/cwr"
RBEL = Path(os.environ.get("RBEL", ROOT / "tmp/cwr-rbel")).resolve()
CI = ("config", "check", "--target", "ci")
CALENDAR = ("calendar", "find-time", "--minutes", "30")


class Terminal(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.project = self.root / "cwr.rbel.md"
        shutil.copyfile(ROOT / self.project.name, self.project)
        shutil.copytree(ROOT / "config", self.root / "config")
        self.outputs = []
        for name in (".github/workflows/rbel-tests.yml", "infra/github/ci.json"):
            path = self.root / name
            path.parent.mkdir(parents=True)
            shutil.copyfile(ROOT / name, path)
            self.outputs.append(path)

    def snapshot(self):
        return [(p.read_bytes(), p.stat().st_mtime_ns, p.stat().st_ino)
                if p.exists() else None for p in self.outputs]

    def call(self, *args, error=None, exe=CWR):
        before = self.snapshot()
        result = subprocess.run([exe, *args], cwd=self.root, capture_output=True,
                                text=True, env=dict(os.environ, RBEL=str(RBEL)), timeout=120)
        self.assertEqual(self.snapshot(), before)
        self.assertEqual(result.returncode, int(error is not None), result)
        if error:
            self.assertIn(error, result.stderr)
        return result.stdout

    def test_direct_parity(self):
        for args, action, fields in [(CI, "check", '((target "ci"))'),
                                     (CALENDAR, "find-time", "((minutes 30))")]:
            direct = self.root / "direct.rbel.md"
            direct.write_text(f'''```rbel code=direct
(set runtime (load "~cwr"))
(set software (load "~adapters/software.rbel.md"))
(set project (load "cwr.rbel.md"))
(set graph (project/open))
(set caller (cwr/open--session graph 'person))
(set work (cwr/request--invocation caller '{args[0]} '{action}
  (record/create 'request_id "direct" 'input '{fields}) '(ask)))
(set done (cwr/run--invocation (cwr/open--session graph '{args[0]}) work '(run-{args[0]})))
(record/get (cwr/read--resource caller (cwr/await--outcome caller work)) 'result)
```
''')
            actual = self.call(*args)
            self.assertIn('exit_code 0' if args == CI else 'minutes 30', actual)
            self.assertEqual(actual.strip(), self.call(direct, exe=RBEL).strip())

    def test_stale(self):
        self.outputs[0].write_text("local edits")
        self.outputs[1].unlink()
        self.assertIn("exit_code 1", self.call(*CI, error="Stale:"))

    def trap_handlers(self):
        source = self.project.read_text()
        self.assertEqual(source.count("(session invocation input)"), 2)
        self.project.write_text(source.replace("(session invocation input)",
                                               "(session invocation input) (err 'unexpected-dispatch)"))

    def test_denied(self):
        self.trap_handlers()
        self.project.write_text(self.project.read_text().replace("(ask person (check find-time))", ""))
        for args in (CI, CALENDAR):
            self.assertEqual(self.call(*args, error="permission-denied"), "")

    def test_invalid(self):
        self.trap_handlers()
        for args, error in [
            ((), "Usage"), (("config", "generate"), "unknown-coworker-or-action"),
            (CI[:2], "missing-required-flag"), (CI[:-1], "missing-flag-value"),
            (CI + CI[2:], "duplicate-flag"), (CI + ("--caller", "other"), "unknown-flag"),
            (CI[:-1] + ("other",), "invalid-action-input"),
            (CALENDAR[:-1] + ("30.5",), "expected-integer"),
            (CALENDAR[:-1] + ("45",), "invalid-action-input"),
        ]:
            with self.subTest(args=args):
                self.assertEqual(self.call(*args, error=error), "")

    def test_project_selection(self):
        self.project.write_text(self.project.read_text().replace("find-time", "suggest"))
        self.assertIn("minutes 60", self.call("calendar", "suggest", "--minutes", "60"))
        self.call(*CALENDAR, error="unknown-coworker-or-action")
        self.project.unlink()
        self.call(*CI, error="trusted project root")


if __name__ == "__main__":
    unittest.main()
