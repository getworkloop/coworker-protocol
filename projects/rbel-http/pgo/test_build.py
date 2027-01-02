"""Exercise the build contract without two release compiles."""

import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import build


class BuildTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(prefix="http build % ")
        self.addCleanup(tmp.cleanup)
        self.project = Path(tmp.name)
        self.plain = self.project / "target/release/rbel-http"
        self.plain.parent.mkdir(parents=True)
        self.plain.write_bytes(b"plain")
        self.guided = self.project / "target/bin/rbel-http"
        self.tools = ("native", "profdata", "rustc", "cargo")
        self.calls = []
        self.raw = b"fresh"

    def run_command(self, args, **kwargs):
        self.assertTrue(kwargs["check"])
        if args[0] == "cargo":
            self.calls.append((args, kwargs["env"]["CARGO_ENCODED_RUSTFLAGS"]))
            target = args[args.index("--target-dir") + 1]
            binary = target / "native/release/rbel-http"
            binary.parent.mkdir(parents=True, exist_ok=True)
            binary.write_text(args[1])
        elif args[1] == "merge":
            self.assertEqual(args[3].read_bytes(), b"fresh")
            args[-1].write_bytes(b"merged")

    def train(self, binary, work):
        self.assertEqual(binary.read_text(), "rustc")
        if self.raw is not None:
            (work / "train.profraw").write_bytes(self.raw)

    def invoke(self, second=None):
        with patch.object(build, "PROJECT", self.project), \
                patch.object(build, "toolchain", side_effect=[self.tools, second or self.tools]), \
                patch.object(build, "train", self.train), \
                patch.object(build, "output", return_value="Maximum function count: 1"), \
                patch.object(build.subprocess, "run", self.run_command):
            build.build()

    def test_matching_targets_and_separate_outputs(self):
        self.invoke()
        (generate, flag), (use, profile) = self.calls
        for args in (generate, use):
            self.assertEqual(args[args.index("--target") + 1], "native")
            self.assertIn("--locked", args)
            self.assertIn("--release", args)
        self.assertTrue(generate[-1].endswith("finish.o"))
        self.assertNotIn("--", use)
        self.assertEqual(flag, "-Cprofile-generate")
        self.assertTrue(profile.startswith("-Cprofile-use="))
        self.assertEqual(self.guided.read_bytes(), b"build")
        self.assertEqual(self.plain.read_bytes(), b"plain")
        self.assertEqual(list(self.guided.parent.iterdir()), [self.guided])

    def test_stale_files_cannot_replace_missing_or_empty_profile(self):
        self.guided.parent.mkdir()
        for name in ("train.profraw", "merged.profdata"):
            (self.guided.parent / name).write_bytes(b"stale")
        for self.raw in (None, b""):
            with self.assertRaisesRegex(SystemExit, "Missing or empty"):
                self.invoke()
        self.assertFalse(self.guided.exists())
        self.assertEqual(self.plain.read_bytes(), b"plain")

    def test_toolchain_change_stops_before_use(self):
        with self.assertRaisesRegex(SystemExit, "Toolchain changed"):
            self.invoke(("native", "profdata", "new rustc", "cargo"))
        self.assertEqual(len(self.calls), 1)
        self.assertFalse(self.guided.exists())
        self.assertEqual(self.plain.read_bytes(), b"plain")
