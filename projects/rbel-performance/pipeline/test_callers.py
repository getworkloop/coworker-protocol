"""Replay the #225 archive and exercise the caller command with tiny stand-ins."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from . import callers, common
from .common import MICRO, digest, save


class CallerTests(unittest.TestCase):
    def test_every_225_stage_matches_archived_totals(self):
        total = 0
        for family in callers.FAMILIES:
            doc = callers.EXAMPLES / family / "workloads.rbel.md"
            for label in ("base213", "base224"):
                folder = doc.parent / label
                saved = callers.read(folder / "design.json")
                plan = callers.design(family, doc, {"commit": saved["baseline"]},
                                      {"commit": saved["candidate"]})
                self.assertEqual(plan["calls"], saved["calls"])
                for stage, n in callers.STAGES.items():
                    with self.subTest(family=family, ref=label, stage=stage):
                        rows = callers.read_pairs(folder / f"{stage}.jsonl", plan["calls"].keys(), n)
                        summary = {k: callers._summarize(rows, k, 1) for k in plan["calls"]}
                        results = callers.totals(summary, plan["calls"])
                        self.assertEqual(results, callers.read(folder / f"{stage}-totals.json"))
                        total += len(results)
        self.assertEqual(total, 49 * 2 * 3)

    def test_batch_boundary_is_independent_of_operation(self):
        for a, b, expected in [(1e-6, 1.1e-6, False), (8e-7, 9e-7, True), (8e-7, 8.99e-7, False)]:
            rows = [{"A": {"test": a}, "B": {"test": b}}] * 10
            result = callers.totals({"test": callers._summarize(rows, "test", 1)}, {"test": 5})
            self.assertEqual(result["test"]["material"], expected)
            self.assertLess(result["test"]["paired_delta_ns_per_call"], 500)

    def test_reference_build_requires_tree_host_and_digests(self):
        with tempfile.TemporaryDirectory() as tmp, patch.object(common, "git", return_value="tree"):
            root = Path(tmp)
            info = dict(reference="host", build="native-pgo")
            (root / "native").write_bytes(b"before")
            (root / "suite.txt").write_bytes(b"suite")
            record = dict(commit="1" * 40, tree="tree", toolchain=info,
                          native_sha256=digest(root / "native"), suite_sha256=digest(root / "suite.txt"))
            common.check_build(root, record, info)
            for change in (dict(tree="other"), dict(toolchain=dict(info, reference="other")),
                           dict(suite_sha256="bad"), dict(native_sha256="bad")):
                with self.subTest(change=change), self.assertRaises(ValueError):
                    common.check_build(root, {**record, **change}, info)

    def test_candidate_bound_to_both_references(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "primary").mkdir()
            base = dict(commit="current", native_sha256="before", toolchain={})
            frozen = dict(commit=callers.policy.FROZEN, native_sha256="first", suite_sha256="suite")
            trial = dict(policy=callers.policy.POLICY, base="current", document=str(MICRO),
                         native_sha256="after", toolchain={}, cumulative=dict(frozen))
            save(root / "baseline.json", base)
            save(root / "primary/inputs.json", dict(base="before", candidate="after", document=digest(MICRO)))
            with (patch.object(callers, "validate_local", return_value=trial),
                  patch.object(callers, "check_build"),
                  patch.object(callers, "frozen_base", return_value=(root, frozen))):
                _, refs = callers.references(root, root, root, False)
                self.assertEqual(set(refs), {"current", "frozen"})
                frozen["native_sha256"] = "changed"
                with self.assertRaisesRegex(ValueError, "Frozen"):
                    callers.references(root, root, root, False)
                trial["base"] = "unrelated"
                with self.assertRaisesRegex(ValueError, "Current"):
                    callers.references(root, root, root, False)

    def test_collect_then_replay_without_executing_or_editing_inputs(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            doc = callers.EXAMPLES / "somecall/workloads.rbel.md"
            trial = dict(commit="trial", policy="material-v1", recheck=dict(findings=[]))
            base = dict(commit="current")
            source, baseline, out = root / "trial", root / "base", root / "out"
            for folder, value in [(baseline, "0.0000001"), (source, "0.00000012")]:
                folder.mkdir()
                executable = folder / "native"
                executable.write_text("#!/bin/sh\n" + "".join(
                    f"echo '{k} {value}'\n" for k in callers.workloads(doc)))
                executable.chmod(0o700)
            base["native_sha256"] = digest(baseline / "native")
            trial["native_sha256"] = digest(source / "native")

            def replay(target, saved=None):
                with (patch.object(callers, "references", return_value=(trial, {"current": (baseline, base)})),
                      patch.object(callers, "check_power")):
                    callers.replay(source, baseline, target, families=["somecall"], saved=saved)

            replay(out)
            first = (out / "report.md").read_text()
            self.assertIn("stress / component", first)
            self.assertIn("public map, eight callbacks", first)
            self.assertIn("+20.00 | +160.000 | 10/10 | loop", first)
            self.assertFalse((out / "verification.json").exists())
            with patch.object(callers, "measure_pairs", side_effect=AssertionError):
                replay(root / "copy", out)
                self.assertEqual(first, (root / "copy/report.md").read_text())
                folder = out / "somecall/current"
                for name, old, new in [
                    ("design.json", "8000", "8001"),
                    ("control/inputs.json", digest(baseline / "native"), digest(source / "native")),
                    ("repeat/pairs.jsonl", "AB", "BA"), ("repeat/pairs.jsonl", "1.2e-07", "1.3e-07"),
                    ("repeat/summary.json", "10,", "11,"), ("repeat-totals.json", "8000", "2"),
                ]:
                    path = folder / name
                    text = path.read_text()
                    self.assertIn(old, text)
                    path.write_text(text.replace(old, new, 1))
                    target = root / (name.replace("/", "-") + new)
                    with self.subTest(file=name, edit=new), self.assertRaises(ValueError):
                        replay(target, out)
                    self.assertFalse((target / "report.md").exists())
                    path.write_text(text)
