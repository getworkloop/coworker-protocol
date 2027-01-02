"""Check release selection without compiling or training a server."""

import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path


class ReleaseTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(prefix="http release ")
        self.addCleanup(tmp.cleanup)
        self.project = Path(tmp.name)
        self.script = self.project / "build.sh"
        shutil.copy(Path(__file__).resolve().parents[1] / "build.sh", self.script)
        self.release = self.project / "target/bin/rbel-http"
        self.release.parent.mkdir(parents=True)
        self.release.write_text("previous")
        self.stub("python3", 'echo "$@"\nexit 7')
        self.stub("cargo", """
            test "$1 $2 $3" = "build --release --locked"
            while [ "$1" != --target-dir ]; do shift; done
            mkdir -p "$2/release"
            printf plain > "$2/release/rbel-http"
            exit "${CARGO_RESULT:-0}"
        """)

    def stub(self, name, body):
        path = self.project / name
        path.write_text("#!/bin/sh\nset -eu\n" + body + "\n")
        path.chmod(0o755)

    def invoke(self, *args, cargo_result=0):
        env = dict(os.environ, PATH=f"{self.project}:{os.environ['PATH']}",
                   CARGO_RESULT=str(cargo_result))
        return subprocess.run([self.script, *args], cwd=self.release.parent, env=env,
                              capture_output=True, text=True)

    def test_default_and_explicit_pgo_propagate_training_failure(self):
        for args in ([], ["--pgo"]):
            result = self.invoke(*args)
            self.assertEqual(result.stdout.strip(), "-I pgo/build.py")
            self.assertEqual(result.returncode, 7)
            self.assertEqual(self.release.read_text(), "previous")

    def test_opt_out_replaces_release_only_on_success(self):
        self.assertEqual(self.invoke("--no-pgo", cargo_result=8).returncode, 8)
        self.assertEqual(self.release.read_text(), "previous")
        self.assertEqual(self.invoke("--no-pgo").returncode, 0)
        self.assertEqual(self.release.read_text(), "plain")
        self.assertEqual(list(self.release.parent.iterdir()), [self.release])

    def test_reject_unknown_or_mixed_options(self):
        for args in (["--plain"], ["--no-pgo", "--pgo"], ["--pgo", "--no-pgo"]):
            self.assertEqual(self.invoke(*args).returncode, 2)
            self.assertEqual(self.release.read_text(), "previous")
