"""Caller prechecks with synthetic inputs. Never run a binary or take the host lock."""
from contextlib import ExitStack, redirect_stdout
from io import StringIO
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

import experiment
from . import accept, caller_precheck as early, callers, ci, common, pairs, refresh
from .common import FOCUS, PROJECT, digest, save


class PrecheckTests(unittest.TestCase):
    def setUp(self):
        stack = ExitStack()
        self.addCleanup(stack.close)
        root = Path(stack.enter_context(tempfile.TemporaryDirectory()))
        self.out = root / "diagnostic"
        self.source, self.main, self.frozen = (root / p for p in ("early", "main", "frozen"))
        for folder, value in [(self.source, "1.2e-6"), (self.main, "1e-6"), (self.frozen, "2e-6")]:
            folder.mkdir()
            (folder / "native").write_text(value)
            (folder / "native").chmod(0o700)
        self.commit = "c" * 40
        head = "a" * 40
        info = dict(build="native-pgo", reference="host")
        for doc in FOCUS:
            refresh.focus_path(self.main, doc).write_text(
                "".join(f"{key} 0.001\n" for key in pairs.workloads(doc)) * 5)
        focus = {str(doc): refresh.read_focus(self.main, doc) for doc in FOCUS}
        for folder, rev in [(self.main, head), (self.frozen, ci.policy.FROZEN)]:
            suite = folder / "suite.txt"
            suite.write_bytes((PROJECT / "results/json-parallel/main/suite.txt").read_bytes())
            save(folder / "baseline.json", dict(
                commit=rev, tree="b" * 40, toolchain=info, focus_seconds=focus,
                native_sha256=digest(folder / "native"), suite_sha256=digest(suite)))

        def git(*args):
            return {"rev-parse": "b" * 40 if args[-1].endswith("^{tree}") else head,
                    "merge-base": head, "ls-files": args[-1], "diff": ""}[args[0]]

        def replace(module, name, **kw):
            return stack.enter_context(patch.object(module, name, **kw))

        replace(accept, "git", side_effect=git)
        replace(common, "git", side_effect=git)
        replace(accept, "toolchain", return_value=info)
        replace(early, "checkout", return_value=dict(commit=self.commit, tree="d" * 40))
        self.power = replace(early, "check_power")
        self.stage_power = replace(callers, "check_power")
        self.lock = replace(experiment, "measurement_lock")
        self.measure = replace(pairs, "_measure", side_effect=lambda binary, doc, cwd, keys, err:
                               {k: float(binary.read_text()) for k in keys})
        self.args = ["capture", "--source", self.source, "--commit", self.commit,
                     "--native-sha256", digest(self.source / "native"), "--baseline", self.main,
                     "--frozen", self.frozen, "--out", self.out, "--family", "somecall"]

    def cli(self, *args):
        with patch.object(sys, "argv", ["experiment", "caller-precheck", *map(str, args)]), \
                redirect_stdout(StringIO()) as stdout:
            self.assertEqual(experiment.main(), 0)
        return stdout.getvalue()

    def test_capture_and_offline_replay(self):
        text = self.cli(*self.args)
        self.lock.assert_called_once()
        self.assertEqual(self.power.call_count, 2)
        self.assertEqual(self.stage_power.call_count, 12)
        self.assertEqual(self.measure.call_count, 80)
        self.assertEqual([self.measure.call_args_list[i].args[0].parent.name for i in (0, 10, 20)],
                         ["slot-a", "slot-a", "slot-b"])
        inputs = callers.read(self.out / "inputs.json")
        self.assertIn(str(PROJECT / "pipeline/callers.py"), inputs["tools"])
        self.assertEqual(inputs["toolchain"]["reference"], "host")
        self.assertEqual(inputs["order"]["references"], ["main", "frozen"])
        self.assertEqual(inputs["units"]["raw"], "seconds/call")
        sha = digest(self.out / "diagnostic.json")
        self.assertIn(sha, text)
        self.assertIn("Diagnostic only", text)
        self.assertIn("public map, one callback", text)
        self.assertIn("stress / component", text)
        self.assertIn("main repeat-public-map-one +20.00% +200.00 ns/call", text)
        self.assertIn("frozen repeat-public-map-one -40.00% -800.00 ns/call", text)
        self.lock.side_effect = self.measure.side_effect = self.power.side_effect = AssertionError
        (self.source / "native").unlink()
        self.assertEqual(self.cli("replay", "--saved", self.out, "--sha256", sha),
                         text.split("\n", 1)[1])
        for file in ("local.json", "verification.json", "ci.json"):
            self.assertFalse((self.out / file).exists())
        with (patch.object(ci.subprocess, "run", side_effect=AssertionError),
              self.assertRaises(FileNotFoundError)):
            ci.certify(self.out, 1)
        with self.assertRaises(FileNotFoundError):
            callers.references(self.out, self.main, self.frozen, False)

    def test_bad_inputs_never_measure(self):
        for name, value in [("--commit", "e" * 40), ("--native-sha256", "0" * 64)]:
            args = self.args.copy()
            args[args.index(name) + 1] = value
            with self.assertRaisesRegex(ValueError, "build identity"):
                self.cli(*args)
        with patch.object(accept, "toolchain", return_value=dict(reference="another host")):
            with self.assertRaisesRegex(ValueError, "Toolchain mismatch"):
                self.cli(*self.args)
        (self.frozen / "native").write_text("changed")
        with self.assertRaisesRegex(ValueError, "Frozen baseline"):
            self.cli(*self.args)
        self.measure.assert_not_called()

    def test_busy_or_off_power_does_not_start(self):
        self.lock.return_value.__enter__.side_effect = RuntimeError("busy")
        with self.assertRaisesRegex(RuntimeError, "busy"):
            self.cli(*self.args)
        self.lock.return_value.__enter__.side_effect = None
        self.power.side_effect = ValueError("off AC")
        with self.assertRaisesRegex(ValueError, "off AC"):
            self.cli(*self.args)
        self.measure.assert_not_called()
        self.assertFalse(self.out.exists())

    def test_changed_build_leaves_only_partial_evidence(self):
        def change():
            if self.power.call_count == 2:
                (self.source / "native").write_text("changed")

        self.power.side_effect = change
        with self.assertRaisesRegex(ValueError, "build identity"):
            self.cli(*self.args)
        self.assertTrue((self.out / "callers/somecall/main/replay.json").is_file())
        self.assertFalse((self.out / "diagnostic.json").exists())

    def test_edit_to_prior_reference_prevents_completion(self):
        def change():
            if self.stage_power.call_count == 7:  # Start of frozen measurements.
                save(self.out / "callers/somecall/main/replay.json", {})

        self.stage_power.side_effect = change
        with self.assertRaisesRegex(ValueError, "Precheck mismatch"):
            self.cli(*self.args)
        self.assertFalse((self.out / "diagnostic.json").exists())

    def test_altered_incomplete_and_mixed_records(self):
        self.cli(*self.args)
        folder = self.out / "callers/somecall/main"
        manifest = self.out / "diagnostic.json"
        sha = digest(manifest)
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            early.replay(self.out, "0" * 64)
        for file, before, after in [
            (self.out / "inputs.json", "ns/call", "ms/call"),
            (self.out / "inputs.json", early.FORMAT, "verification"),
            (self.out / "inputs.json", '"somecall"', '"sortcall"'),
            (self.out / "inputs.json", ci.policy.FROZEN, "f" * 40),
            (self.out / "inputs.json", '"slot_a": "B"', '"slot_a": "A"'),
            (folder / "design.json", self.commit, "f" * 40),
            (folder / "control/inputs.json", digest(self.main / "native"), digest(self.frozen / "native")),
            (folder / "repeat/pairs.jsonl", "AB", "BA"),
            (folder / "replay.json", "pairs_sha256", "other_hash"),
        ]:
            with self.subTest(file=file, change=after):
                old = file.read_text()
                self.assertIn(before, old)
                file.write_text(old.replace(before, after, 1))
                with self.assertRaisesRegex(ValueError, "changed diagnostic"):
                    early.replay(self.out, sha)
                # Even a freshly hashed bundle must agree with its raw pairs and design.
                save(manifest, dict(format=early.FORMAT, files=early.inventory(self.out)))
                with self.assertRaises(ValueError):
                    early.replay(self.out, digest(manifest))
                file.write_text(old)
                save(manifest, dict(format=early.FORMAT, files=early.inventory(self.out)))
        (folder / "repeat/summary.json").unlink()
        with self.assertRaisesRegex(ValueError, "Incomplete"):
            early.replay(self.out, sha)
