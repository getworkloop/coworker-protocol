"""Exercise the local decision with real reports and stand-ins for expensive stages."""
from contextlib import ExitStack
import json
from pathlib import Path
import tempfile
from threading import Barrier, Event
import unittest
from unittest.mock import patch

from . import accept
from .common import MICRO, PROJECT, digest, save

RESULTS = PROJECT / "results/json-parallel"
KEY = "json-decode-string-1"
BASE = accept.policy.FROZEN
TREE = "b" * 40


class AcceptanceTest(unittest.TestCase):
    def setUp(self):
        stack = ExitStack()
        self.addCleanup(stack.close)
        root = Path(stack.enter_context(tempfile.TemporaryDirectory()))
        self.base = root / "main"
        self.out = root / "trial"
        self.base.mkdir()
        (self.base / "native").write_bytes(b"baseline")
        self.suite = (RESULTS / "main/suite.txt").read_text()
        (self.base / "suite.txt").write_text(self.suite)
        self.info = dict(commit=BASE, tree=TREE, toolchain={"reference": "laptop"},
                         native_sha256=digest(self.base / "native"),
                         suite_sha256=digest(self.base / "suite.txt"))
        save(self.base / "baseline.json", self.info)

        def replace(name, **kwargs):
            return stack.enter_context(patch.object(accept, name, **kwargs))

        def git(*args):
            return {"rev-parse": TREE if args[-1].endswith("^{tree}") else BASE,
                    "merge-base": BASE, "ls-files": str(MICRO), "diff": ""}[args[0]]

        def build(path, script, *args):
            if script.name == "bench.sh":
                path.write_text(self.suite)
            else:
                args[0].write_bytes(b"built")

        def native(out):
            (out / "native").write_bytes(b"native")
            return digest(out / "native")

        self.git = replace("git", side_effect=git)
        self.tool = replace("toolchain", return_value=dict(self.info["toolchain"]))
        replace("checkout", return_value={"commit": "c" * 40, "tree": "d" * 40})
        replace("check_power")
        self.native = replace("build_native", side_effect=native)
        self.focus = replace("rust_checks", return_value={"focused": 66, "disabled": 4})
        self.build = replace("run", side_effect=build)
        replace("native_checks", return_value={"cli": 35})
        self.wasm = replace("wasm_checks", return_value={"cli": 65})
        row = dict(wins=5, groups=5, gain_pct=15, saving_seconds=0.001)
        self.primary = replace("run_pairs", return_value={
            "thresholds": {KEY: 2}, "screening": {KEY: row},
            "confirmation": {KEY: dict(row, wins=10, groups=10)}, "passed": True})
        self.secondary = replace("measure_pairs", return_value={KEY: row})

    def verify(self, **kwargs):
        return accept.local_run(self.base, self.out, MICRO, [KEY], 3, "Reduce binding work", **kwargs)

    def test_parallel_builds_finish_before_timing_and_keep_all_checks(self):
        ready = Barrier(3, timeout=5)
        checks_done = Event()
        build, native = self.build.side_effect, self.native.side_effect

        def make(path, script, *args):
            if script.name == "build.sh":
                ready.wait()
            return build(path, script, *args)

        def make_native(out):
            ready.wait()
            return native(out)

        def parity(*args):
            self.assertTrue((self.out / "candidate.wasm").exists())
            checks_done.set()
            return {"cli": 65}

        def primary(*args):
            self.assertTrue(checks_done.is_set())
            self.focus.assert_called_once()
            return self.primary.return_value

        self.build.side_effect = make
        self.native.side_effect = make_native
        self.wasm.side_effect = parity
        self.primary.side_effect = primary
        result = self.verify(jobs=3)
        self.assertTrue(result["local_passed"])
        self.assertEqual(result["jobs"], 3)
        self.assertEqual(result["wasm_sha256"], digest(self.out / "candidate.wasm"))
        self.assertEqual(result["native_checks"]["cli"], 35)
        self.assertEqual(len(result["task_seconds"]), 5)
        self.assertEqual(result, json.loads((self.out / "local.json").read_text()))
        self.assertIn("Total elapsed", (self.out / "report.md").read_text())
        self.assertEqual(self.build.call_args.args[1].name, "bench.sh")

    def test_failed_parallel_parity_prevents_measurements(self):
        self.wasm.side_effect = ValueError("wrong result")
        with self.assertRaisesRegex(ValueError, "wrong result"):
            self.verify(jobs=2)
        self.primary.assert_not_called()
        self.assertFalse((self.out / "suite.txt").exists())
        self.assertFalse((self.out / "local.json").exists())

    def test_worker_failure_waits_for_running_sibling(self):
        ready = Barrier(2, timeout=5)
        finished = Event()

        def fail():
            ready.wait()
            raise ValueError("failed build")

        def sibling():
            ready.wait()
            finished.set()

        with self.assertRaisesRegex(ValueError, "failed build"):
            accept.prepare({"build": fail, "sibling": sibling}, 2, {})
        self.assertTrue(finished.is_set())

    def test_preflight_failure_precedes_other_builds(self):
        with (patch.object(accept, "rust_preflight", side_effect=ValueError("failed regression")),
              self.assertRaisesRegex(ValueError, "failed regression")):
            self.verify(jobs=3, rust_filters=["some_test"])
        self.native.assert_not_called()
        self.build.assert_not_called()
        self.primary.assert_not_called()

    def test_preflight_reuses_only_this_runs_test_binary(self):
        def preflight(out, filters):
            (out / "tests").write_bytes(b"fresh")
            return dict(tests_sha256=digest(out / "tests"), filters=filters, passed=1)

        with patch.object(accept, "rust_preflight", side_effect=preflight):
            result = self.verify(jobs=2, rust_filters=["some_test"])
        self.assertEqual(result["preflight"]["tests_sha256"], result["tests_sha256"])
        self.assertEqual((self.out / "tests").read_bytes(), b"fresh")
        self.focus.assert_called_once()
        self.wasm.assert_called_once()
        self.assertTrue(result["local_passed"])

    def test_local_success_is_separate_from_certification(self):
        result = self.verify()
        self.assertTrue(result["local_passed"])
        self.assertEqual(self.build.call_args.args[2:],
                         ("--prebuilt", self.out / "tests", self.out / "native"))
        self.assertEqual(result["tests_sha256"], digest(self.out / "tests"))
        self.assertIn("Comparison and rechecks", result["stage_seconds"])
        self.assertEqual(result, json.loads((self.out / "local.json").read_text()))
        self.assertEqual(len(result["secondary"]), len(accept.FOCUS))
        self.assertEqual(len(result["comparison"]["changes_pct"]), 131)
        self.assertEqual(result["suite_sha256"], self.info["suite_sha256"])
        self.assertFalse((self.out / "verification.json").exists())
        with self.assertRaises(FileExistsError):
            self.verify()
        self.primary.assert_called_once()

    def test_single_run_timing_and_report(self):
        self.suite = "Correctness (one run): 86.00 s\n" + self.suite[self.suite.index("Target tier"):]
        result = self.verify()
        self.assertTrue(result["local_passed"])
        self.assertEqual(result["correctness"], {"seconds": 86})
        self.assertEqual((self.out / "suite.txt").read_text(), self.suite)
        self.assertIn("One full correctness run took 86.00 s", (self.out / "report.md").read_text())

    def test_replaced_test_binary_cannot_pass(self):
        def modify(*args):
            (self.out / "tests").write_bytes(b"replaced")
            return {"cli": 65}
        self.wasm.side_effect = modify
        with self.assertRaisesRegex(ValueError, "binary changed"):
            self.verify()
        self.assertFalse((self.out / "local.json").exists())

    def test_failed_screen_retains_report_and_skips_expensive_checks(self):
        self.primary.return_value.update(passed=False, confirmation={})
        result = self.verify()
        self.assertFalse(result["local_passed"])
        self.assertIn("Do not merge", (self.out / "report.md").read_text())
        self.secondary.assert_not_called()
        self.wasm.assert_not_called()
        self.assertFalse((self.out / "suite.txt").exists())

    def test_terminal_regression_needs_review_even_after_warm_recheck(self):
        self.suite = (RESULTS / "parameters/suite.txt").read_text()
        self.secondary.return_value["bel-dedup-characters"] = {"gain_pct": 1}
        result = self.verify()
        self.assertFalse(result["local_passed"])
        self.assertEqual(result["blockers"], ["startup"])

    def test_mismatched_host_and_changed_executable_cannot_start(self):
        self.tool.return_value["reference"] = "studio"
        with self.assertRaisesRegex(ValueError, "Toolchain mismatch"):
            self.verify()
        self.tool.return_value = self.info["toolchain"]
        (self.base / "native").write_bytes(b"other")
        with self.assertRaisesRegex(ValueError, "binary changed"):
            self.verify()
        self.build.assert_not_called()

    def test_changed_document_stops_before_build(self):
        git = self.git.side_effect
        self.git.side_effect = lambda *args: "areas/changed.rbel.md" if args[0] == "diff" else git(*args)
        with self.assertRaisesRegex(ValueError, "runtime-loaded source"):
            self.verify()
        self.build.assert_not_called()

    def test_cumulative_regression_blocks_even_if_current_main_passes(self):
        anchor = self.base.parent / "base213"
        anchor.mkdir()
        for name in ("native", "suite.txt"):
            (anchor / name).write_bytes((self.base / name).read_bytes())
        frozen = "f" * 40
        focus = {str(doc): {KEY: {"median": 1}} for doc in accept.FOCUS}
        focus[str(MICRO)][KEY]["median"] = 0.8
        save(anchor / "baseline.json", dict(self.info, commit=frozen, focus_seconds=focus))
        self.primary.return_value["confirmation"][KEY]["candidate"] = {"median": 1}

        def measure(binary, *args, **kwargs):
            if binary == anchor / "native":
                return {KEY: dict(gain_pct=-25, saving_seconds=-0.2)}
            return {KEY: dict(gain_pct=1, candidate={"median": 1})}

        self.secondary.side_effect = measure
        with patch.object(accept.policy, "FROZEN", frozen):
            result = self.verify()
            self.assertFalse(result["local_passed"])
            self.assertEqual(result["recheck"]["unresolved"], [])
            self.assertIn("Frozen #213", result["blockers"][0])
            self.primary.reset_mock()
            retry = accept.local_run(self.base, self.out.parent / "retry", MICRO, [KEY], 3,
                                     "Try a narrower change", retry_of=self.out, jobs=3)
            self.assertIn("Isolate", retry["blockers"][-1])
            self.primary.assert_not_called()
            self.assertFalse((self.out.parent / "retry/candidate.wasm").exists())

    def test_passing_precheck_does_not_replace_confirmation(self):
        record = self.verify()
        record["recheck"] = accept.policy.assess({str(MICRO): {KEY: dict(gain_pct=-12, saving_seconds=-6e-7)}})
        save(self.out / "local.json", record)
        save(self.out / "local.sha256.json", {"sha256": digest(self.out / "local.json")})
        retry = accept.local_run(self.base, self.out.parent / "retry", MICRO, [KEY], 3,
                                 "Retry after isolation", retry_of=self.out, jobs=2)
        self.assertTrue(retry["local_passed"])
        self.assertEqual(self.wasm.call_count, 2)
        self.assertEqual(self.primary.call_count, 2)
        self.assertIn(str(MICRO), retry["precheck"]["measurements"])
