"""Exercise the built host against isolated local projects."""
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
CWR = ROOT / "coworkers/bin/cwr"
RBEL = Path(os.environ.get("RBEL", ROOT / "tmp/cwr-rbel")).resolve()
CHECK = ("config", "check")
GENERATE = ("config", "generate")
CI = (*CHECK, "--target", "ci")
WRITE_GRANT = "(write-config person (generate))"
CALENDAR = ("calendar", "find-time", "--minutes", "30")


class Terminal(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.project = self.root / "cwr.rbel.md"
        shutil.copyfile(ROOT / self.project.name, self.project)
        shutil.copytree(ROOT / "config", self.root / "config")
        (self.root / "site").mkdir()
        shutil.copyfile(ROOT / "site/site.rbel.md", self.root / "site/site.rbel.md")
        source = Path("areas/rbel/integrations/typescript/build-wasm.rbel.md")
        (self.root / source.parent).mkdir(parents=True)
        shutil.copyfile(ROOT / source, self.root / source)
        self.outputs = []
        for name in (".github/workflows/rbel-tests.yml", "infra/github/ci.json",
                     ".github/workflows/jev-shadow.yml", ".github/workflows/link-stack.yml",
                     ".github/workflows/rbel-timing.yml", ".github/workflows/teamworkloop.yml",
                     ".github/CODEOWNERS", "infra/github/rulesets.tf.json",
                     "areas/rbel/integrations/typescript/build-wasm.sh",
                     "experiments/async-host/wrangler.toml", "site/site.json"):
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, path)
            self.outputs.append(path)

    def snapshot(self):
        return [(p.read_bytes() if p.is_file() else None, p.stat().st_mtime_ns, p.stat().st_ino)
                if p.exists() else None for p in self.outputs]

    def call(self, *args, error=None, exe=CWR, writes=False):
        before = self.snapshot()
        result = subprocess.run([exe, *args], cwd=self.root, capture_output=True,
                                text=True, env=dict(os.environ, RBEL=str(RBEL)), timeout=120)
        if not writes:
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
(set runtime (require "~cwr"))
(set software (require "~adapters/software.rbel.md"))
(set project (require "cwr.rbel.md"))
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

    def test_generate_and_check(self):
        self.outputs[-1].unlink()
        self.outputs[-2].write_text("local edits")
        self.assertIn("exit_code 0", self.call(*CI))
        self.assertIn("exit_code 1", self.call(*CHECK, error="site/site.json"))
        for path in self.outputs[:-2]:
            path.write_text("stale")
        expected = dict(target="all", exit_code=0)
        self.assertEqual(json.loads(self.call("--json", *GENERATE, writes=True)), expected)
        for path in self.outputs:
            self.assertEqual(path.read_bytes(), (ROOT / path.relative_to(self.root)).read_bytes())
        self.assertEqual(json.loads(self.call("--json", *CHECK)), expected)

    def test_unregenerated_worker_definition(self):
        source = self.root / "config/wrangler.rbel.md"
        source.write_text(source.read_text().replace("rbel-async-spike", "updated-worker"))
        result = self.call("--json", *CHECK, error="cwr config generate")
        self.assertEqual(json.loads(result), dict(target="all", exit_code=1))
        self.call(*GENERATE, writes=True)
        self.assertIn("updated-worker", (self.root / "experiments/async-host/wrangler.toml").read_text())
        self.assertIn("exit_code 0", self.call(*CHECK))

    def test_generation_failure_preserves_previous_outputs(self):
        for path in self.outputs[:-1]:
            path.write_text("local edits")
        destination = self.outputs[-1]
        destination.unlink()
        destination.mkdir()
        result = self.call("--json", *GENERATE, error="site/site.json")
        self.assertEqual(json.loads(result), dict(target="all", exit_code=1))
        self.assertTrue(destination.is_dir())

    def test_check_only(self):
        self.project.write_text(self.project.read_text().replace(WRITE_GRANT, ""))
        self.assertIn("exit_code 0", self.call(*CHECK))
        self.assertNotIn("cwr config generate", self.call("config", "--help"))
        self.outputs[-1].unlink()
        self.call(*GENERATE, error="permission-denied")

    def trap_handlers(self):
        source = self.project.read_text()
        self.assertEqual(source.count("(session invocation input)"), 3)
        self.project.write_text(source.replace("(session invocation input)",
                                               "(session invocation input) (err 'unexpected-dispatch)"))

    def test_help(self):
        self.trap_handlers()
        root = self.call("--help")
        self.assertIn("cwr config check [--target <string>]", root)
        self.assertIn("cwr calendar find-time --minutes <integer>", root)
        group = self.call("config", "--help")
        self.assertIn("Check all generated files", group)
        self.assertIn("cwr config generate", group)
        self.assertNotIn("calendar", group)
        self.assertIn("Example: cwr config check --target ci",
                      self.call("config", "check", "--help"))
        self.call("config", "missing", "--help", error="try cwr --help")
        self.call(*CI[:-1], "--help", error="invalid-action-input")

    def test_filtered_help(self):
        self.trap_handlers()
        self.project.write_text(self.project.read_text().replace(WRITE_GRANT, "").replace(
            "(ask person (check find-time))", "(ask person (find-time))"
        ).replace("find-time", "suggest").replace("(required) (example \"30\")", "(example \"30\")"))
        root = self.call("--help")
        self.assertIn("calendar suggest [--minutes <integer>]", root)
        self.assertNotIn("config", root)
        for path in [("config",), ("config", "check")]:
            self.assertEqual(self.call(*path, "--help", error="try cwr --help"), "")
        actions = json.loads(self.call("--json", "--help"))
        self.assertEqual(len(actions), 1)
        self.assertEqual(actions[0]["action"], "suggest")
        self.assertEqual(actions[0]["input"], [
            dict(name="minutes", type="integer", required=False, example="30")])

    def test_help_quotes_examples(self):
        example = "Sam's day"
        self.project.write_text(self.project.read_text().replace(
            '(example "ci")', f'(example "{example}")'))
        line = self.call("config", "check", "--help").splitlines()[-1]
        self.assertEqual(shlex.split(line), ["Example:", "cwr", *CI[:-1], example])

    def test_no_handler(self):
        source = self.project.read_text()
        bindings = "(map actions (function ((name contract handler)) (list route name handler)))"
        self.assertEqual(source.count(bindings), 1)
        self.project.write_text(source.replace(bindings, "nil"))
        self.assertEqual(json.loads(self.call("--json", "--help")), [])

    def test_json(self):
        self.assertEqual(json.loads(self.call("--json", *CALENDAR)),
                         dict(start="Tuesday 10 am", minutes=30))
        self.assertEqual(json.loads(self.call("--json", *CI)), dict(target="ci", exit_code=0))
        action, = json.loads(self.call("--json", "config", "check", "--help"))
        self.assertEqual(action["coworker"], "config")
        self.assertFalse(action["input"][0]["required"])

    def test_json_help_missing_text(self):
        self.project.write_text(self.project.read_text().replace(
            '"Find a fictional meeting slot for 30 or 60 minutes."', "nil"
        ).replace(' (example "30")', ""))
        actions = json.loads(self.call("--json", "--help"))
        by_name = {action["action"]: action for action in actions}
        self.assertEqual(by_name["generate"]["input"], [])
        self.assertEqual(by_name["check"]["input"][0]["example"], "ci")
        meeting = by_name["find-time"]
        self.assertIsNone(meeting["description"])
        field, = meeting["input"]
        self.assertIs(field["required"], True)
        self.assertIsNone(field["example"])

    def test_json_empty_result(self):
        self.project.write_text(self.project.read_text().replace(
            """(record/create 'start "Tuesday 10 am" 'minutes (record/get input 'minutes))""", "nil"
        ).replace("""(and (string? (record/get result 'start))
             (= (record/get input 'minutes) (record/get result 'minutes)))""", "(not result)"))
        self.assertEqual(json.loads(self.call("--json", *CALENDAR)), {})

    def test_denied(self):
        self.trap_handlers()
        self.project.write_text(self.project.read_text().replace(WRITE_GRANT, "").replace(
            "(ask person (check find-time))", ""))
        self.assertEqual(json.loads(self.call("--json", "--help")), [])
        for args in (CI, CHECK, GENERATE, CALENDAR):
            self.assertEqual(self.call(*args, error="permission-denied"), "")

    def test_invalid(self):
        self.trap_handlers()
        for args, error in [
            ((), "Usage"), (("config", "missing"), "unknown-coworker-or-action"),
            (CALENDAR[:2], "missing-required-flag"), (CI[:-1], "missing-flag-value"),
            (GENERATE + CI[2:], "unknown-flag"),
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
