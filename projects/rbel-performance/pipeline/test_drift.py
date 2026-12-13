"""Check post-merge diagnostics with archived readings and stand-in binaries only."""
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from . import common, drift, refresh
from .common import FOCUS, MICRO, NOTIFICATION, PROJECT, SCALING, SCHEMA, digest, save
from .pairs import _summarize


class DriftTests(unittest.TestCase):
    def test_archived_clean_samples_and_width_signal(self):
        root = PROJECT / "results/json-segments-225/m4-main-225"
        fresh = {doc: refresh.read_focus(root, doc) for doc in FOCUS}
        self.assertEqual(sum(map(len, fresh.values())), 61)
        self.assertEqual(fresh[SCHEMA]["codex-thread-start-decode"]["median"], 0.039057458)
        key = "decode-width-2-properties"
        previous = fresh[SCALING][key]["median"]
        # Five original clean #226 observations, before the two placement checks.
        readings = [0.002976541, 0.002934458, 0.003150792, 0.003286333, 0.003323500]
        samples = [[f"{key} {value}"] for value in readings]
        actual = refresh.focus_summary({key}, samples, SCALING)[key]["median"]
        self.assertAlmostEqual(100 * (actual / previous - 1), 11.389527, places=6)
        for invalid in (samples[:-1], samples + samples[:1], samples[:4] + [samples[0] * 2]):
            with self.assertRaises(ValueError):
                refresh.focus_summary({key}, invalid, SCALING)

    def test_target_loss_and_new_sibling_survive_a_quiet_combined_result(self):
        self.assertTrue(drift.lost_target(MICRO, 0.00099, 0.001))
        for doc in (SCHEMA, NOTIFICATION):
            self.assertFalse(drift.lost_target(doc, 0.00099, 0.001))
            self.assertTrue(drift.lost_target(doc, 0.001, 0.00101))
        cases = {str(MICRO): {"first": {"accepted": dict(flagged=True, lost_target=True)}},
                 str(SCALING): {"second": {"previous": dict(flagged=True)}}}
        self.assertEqual(drift.select(cases, False), dict(accepted=list(cases), previous=[str(SCALING)]))
        stable = dict(gain_pct=-10, baseline=dict(median=0.002), candidate=dict(median=0.0022))
        results = dict(direct={"sibling": dict(stable, gain_pct=-10.01)},
                       swapped={"sibling": stable}, combined={"sibling": stable})
        issues = drift.review(cases, {"accepted": {str(MICRO): results}, "previous": {}})
        self.assertEqual(len(issues), 2)
        self.assertIn("first lost its target", issues[0])
        self.assertIn("sibling needs investigation (direct)", issues[1])


class RefreshIntegrationTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.source = self.root / "clean"
        self.accepted = self.root / "accepted"
        self.prior = self.root / "prior"
        self.key = "codex-thread-start-decode"
        self.env = dict(reference="test-host", build="native-pgo")
        self.start = dict(commit="a" * 40, tree="b" * 40)
        for folder in (self.prior, self.accepted):
            folder.mkdir()
            (folder / "suite.txt").write_bytes(b"verified report")
            self.binary(folder, "0.030", "0.030")
        sha = digest(self.accepted / "suite.txt")

        def replace(module, name, **kwargs):
            return self.enterContext(patch.object(module, name, **kwargs))

        for module in (drift, refresh):
            replace(module, "FOCUS", new=(SCHEMA,))
            replace(module, "check_power")
        replace(refresh, "checkout", return_value=self.start)
        replace(refresh, "toolchain", return_value=self.env)
        replace(refresh, "git", side_effect=lambda *a: "main" if a[0] == "branch" else self.start["commit"])
        replace(common, "git", return_value=self.start["tree"])
        self.full = replace(refresh, "run", side_effect=AssertionError("Unexpected build or suite"))
        self.build = replace(refresh, "build_native", side_effect=lambda p: self.binary(p, "0.034", "0.030"))
        refresh.focus_path(self.prior, SCHEMA).write_text(f"{self.key} 0.030\n" * 5)
        prev = dict(commit="c" * 40, tree=self.start["tree"], toolchain=self.env, suite_sha256=sha,
                    native_sha256=digest(self.prior / "native"),
                    focus_seconds={str(SCHEMA): refresh.read_focus(self.prior, SCHEMA)})
        save(self.prior / "baseline.json", prev)
        primary = self.accepted / "primary"
        primary.mkdir()
        inputs = dict(document=digest(SCHEMA), base=prev["native_sha256"],
                      candidate=digest(self.accepted / "native"))
        save(primary / "inputs.json", inputs)
        rows = [dict(order="BA" if i % 2 else "AB", A={self.key: 0.040}, B={self.key: 0.030})
                for i in range(20)]
        (primary / "confirm.jsonl").write_text("".join(json.dumps(row) + "\n" for row in rows))
        summary = {self.key: _summarize(rows, self.key, 2)}
        trial = dict(commit="d" * 40, tree=self.start["tree"], base=prev["commit"], toolchain=self.env,
                     native_sha256=inputs["candidate"], suite_sha256=sha, document=str(SCHEMA),
                     group_size=2, primaries=[self.key], confirmation=summary, secondary={str(SCHEMA): summary})
        replace(refresh, "reuse_suite", return_value=trial)

    def binary(self, root, fresh, swapped):
        path = root / "native"
        path.write_text(f"""#!/bin/sh
set -eu
test "$1" = --benchmark
case "$0" in
    */slot-a/native) echo {self.key} {swapped} ;;
    */slot-b/native) echo {self.key} 0.030 ;;
    *) echo {self.key} {fresh} ;;
esac
""")
        path.chmod(0o700)
        return digest(path)

    def run_refresh(self, **options):
        return refresh.refresh(self.source, self.accepted, previous=self.prior, **options)

    def test_exact_refresh_replays_both_builds_and_keeps_five_fresh_samples(self):
        record = self.run_refresh()
        self.build.assert_called_once()
        self.full.assert_not_called()
        root = self.source / "drift"
        self.assertEqual(record["focus_seconds"][str(SCHEMA)][self.key]["median"], 0.034)
        self.assertEqual(len(refresh.focus_path(self.source, SCHEMA).read_text().splitlines()), 5)
        before = digest(self.source / "baseline.json")
        for ref in ("accepted", "previous"):
            folder = root / ref / SCHEMA.stem
            for name, n in [("control", 5), ("direct", 10), ("swapped", 10)]:
                self.assertEqual(len((folder / f"{name}.jsonl").read_text().splitlines()), n)
            summary = json.loads((folder / "combined.json").read_text())[self.key]
            self.assertEqual((summary["groups"], summary["candidate"]["median"]), (20, 0.030))
        with patch.object(drift, "_Trial", side_effect=AssertionError("Offline replay timed")):
            def replay(name):
                return drift.diagnose(self.source, self.accepted, self.prior, self.root / name)
            self.assertTrue(replay("offline"))
            self.assertEqual((root / "summary.json").read_bytes(), (self.root / "offline/summary.json").read_bytes())
            with self.assertRaisesRegex(ValueError, "outside"):
                replay("clean/nested")
            with self.assertRaisesRegex(ValueError, "No saved accepted"):
                drift.diagnose(self.source, self.accepted, self.prior, self.root / "wrong",
                               accepted_pairs=self.root / "missing")
            (folder / "combined.json").write_text("{}")
            with self.assertRaisesRegex(ValueError, "Inconsistent"):
                replay("corrupt")
            self.assertEqual(before, digest(self.source / "baseline.json"))

    def test_manual_repeat_keeps_placement_failure_without_publishing(self):
        self.build.side_effect = lambda p: self.binary(p, "0.030", "0.0345")
        with self.assertRaisesRegex(ValueError, "fresh full refresh"):
            self.run_refresh(repeat_all=True)
        report = (self.source / "drift/report.md").read_text()
        self.assertIn("Manual repeat", report)
        self.assertIn("needs investigation (swapped)", report)
        self.assertNotIn("needs investigation (combined)", report)
        self.assertTrue((self.source / "drift/accepted" / SCHEMA.stem / "swapped.jsonl").is_file())
        self.assertFalse((self.source / "baseline.json").exists())

    def test_invalid_acceptance_stops_before_build(self):
        (self.accepted / "primary/confirm.jsonl").write_text("")
        with self.assertRaisesRegex(ValueError, "20 pairs"):
            self.run_refresh()
        self.build.assert_not_called()
        self.assertFalse((self.source / "baseline.json").exists())

    def test_discovery_and_unmatched_trees_cannot_supply_drift_evidence(self):
        with self.assertRaisesRegex(ValueError, "outside"):
            refresh.refresh(self.prior / "nested", self.accepted, previous=self.prior)
        with self.assertRaisesRegex(ValueError, "--verified"):
            refresh.refresh(self.source, previous=self.prior)
        with self.assertRaisesRegex(ValueError, "--previous"):
            refresh.refresh(self.source, self.accepted, repeat_all=True)
        with patch.object(refresh, "reuse_suite", return_value=None), self.assertRaisesRegex(ValueError, "exact"):
            drift.initial(self.source, self.accepted, self.prior, dict(self.start, toolchain=self.env))
        self.build.assert_not_called()
