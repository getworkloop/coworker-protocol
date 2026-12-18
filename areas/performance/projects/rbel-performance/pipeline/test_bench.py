"""Run the embedded benchmark script with cheap stand-ins for Rust and the PTY."""
from pathlib import Path
import os
import re
import shutil
import subprocess
import tempfile
import unittest


class BenchTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        for path in ("coworkers/rbel-bootstrap/bench.sh", "areas/rbel/benchmark.rbel.md"):
            (self.root / path).parent.mkdir(parents=True)
            shutil.copy2(path, self.root / path)
        runner = (self.root / "areas/rbel/benchmark.rbel.md").read_text()
        for name in re.findall(r'"((?:[./\w-]+/)?benchmark-[\w-]+\.rbel\.md)"', runner):
            fixture = (self.root / "areas/rbel" / name).resolve()
            self.assertTrue(fixture.is_relative_to(self.root.resolve()))
            fixture.parent.mkdir(parents=True, exist_ok=True)
            fixture.touch()
        (self.root / "areas/rbel/benchmark-0-nano.rbel.md").write_text(
            "```rbel example id=sample\n```\n")
        driver = self.root / "projects/cwp-launch/repro-dungeon-repl.py"
        driver.parent.mkdir(parents=True)
        driver.write_text("""import json, sys
from pathlib import Path
assert sys.argv[2] == "--prebuilt"
assert Path(sys.argv[3]).read_bytes() == Path("native file").read_bytes()
with open("calls", "a") as stream:
    print("replay", file=stream)
phases = [{"phase": name, "elapsed_seconds": 0.01}
          for name in ("startup", "load_prepared_adventure", "examine_bell", "leave_crypt")]
Path(sys.argv[1]).write_text(json.dumps(dict(completed=True, provider_calls=0, phases=phases)))
""")
        self.script("native file", 'test -z "${RBEL_PLANNER_STATS+x}"\ntest "$1" = --benchmark\necho sample >> calls\necho sample 0.000001')
        self.script("test file", "echo tests >> calls\necho 'test result: ok. 10 passed; 0 failed; "
                    "0 ignored; 0 measured; 0 filtered out; finished in 1.23s'")

    def script(self, name, body):
        target = self.root / name
        target.write_text("#!/bin/sh\nset -eu\n" + body + "\n")
        target.chmod(0o700)

    def bench(self, *args):
        return subprocess.run(["sh", "coworkers/rbel-bootstrap/bench.sh", *args],
                              cwd=self.root, env=dict(os.environ, RBEL_PLANNER_STATS="1"),
                              capture_output=True, text=True, timeout=30)

    def test_prebuilt_runs_correctness_once_and_retains_all_samples(self):
        result = self.bench("--prebuilt", "test file", "native file")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("Correctness (one run): 1.23 s", result.stdout)
        self.assertNotIn("Suite median", result.stdout)
        self.assertEqual((self.root / "calls").read_text().splitlines(),
                         ["tests", "replay"] + ["sample", "replay"] * 5)

    def test_failed_or_filtered_correctness_stops_measurements(self):
        for body in ("exit 1", "echo 'test result: ok. 1 passed; 0 failed; 0 ignored; "
                     "0 measured; 2 filtered out; finished in 0.10s'"):
            with self.subTest(body=body):
                self.script("test file", body)
                self.assertNotEqual(self.bench("--prebuilt", "test file", "native file").returncode, 0)
                self.assertFalse((self.root / "calls").exists())

    def test_standalone_still_builds_and_times_five_runs(self):
        self.script("coworkers/rbel-bootstrap/build.sh", """
if [ "$#" = 2 ]; then cp "test file" "$1"; else cp "native file" "$1"; fi
""")
        result = self.bench()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("Suite median 1.23 s", result.stdout)
        self.assertEqual((self.root / "calls").read_text().splitlines().count("tests"), 5)
