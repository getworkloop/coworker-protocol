"""Small fake executables exercise pairing without timing the real evaluator."""

import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from . import pairs


class PairsTest(unittest.TestCase):
    def setUp(self):
        work = tempfile.TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.root = Path(work.name).resolve()
        self.out = self.root / "output"
        self.doc = self.root / "checked.rbel.md"
        self.doc.write_text(
            "```rbel id=first example timing=closure calls=10\n```\n"
            "```rbel id=second example\n```\n"
            "```rbel id=skip example pending\n```\n"
        )
        self.base = self.executable("base", """
            case "$slot" in
                */slot-a) printf 'first 1\\nsecond 1\\n' ;;
                */slot-b) printf 'first 0.987654\\nsecond 0.99\\n' ;;
            esac
        """)
        self.candidate = self.executable("candidate", """
            test -s "$run/thresholds.json"
            printf 'first 0.8\\nsecond 0.9\\n'
        """)

    def executable(self, name, body):
        path = self.root / name
        path.write_text("""#!/bin/sh
            set -eu
            test "$#" = 2
            test "$1" = --benchmark
            slot=${0%/*}
            run=${slot%/*}
            printf '%s|%s|%s|%s\\n' "$PWD" "$2" "$0" """ + name + ' >> "$run/calls"\n' + body)
        path.chmod(0o700)
        return path

    def run_trial(self):
        return pairs.run_pairs(self.base, self.candidate, self.doc,
                               ["first", "second"], self.out, group_size=1)

    def test_distinct_noise_copies_predeclared_floors_and_fresh_swapped_confirmation(self):
        self.out.mkdir()
        result = self.run_trial()
        self.assertTrue(result["passed"])
        self.assertEqual(result["thresholds"], {"first": 2.47, "second": 2.0})
        self.assertEqual(json.loads((self.out / "thresholds.json").read_text()), result["thresholds"])
        self.assertEqual(json.loads((self.out / "summary.json").read_text()), result)
        calls = (self.out / "calls").read_text().splitlines()
        self.assertEqual(len(calls), 40)
        for stage, count in (("noise", 5), ("screen", 5), ("confirm", 10)):
            raw = (self.out / f"{stage}.jsonl").read_text().splitlines()
            self.assertEqual(len(raw), count)
            for i, row in enumerate(raw):
                order = "BA" if i % 2 else "AB"
                self.assertEqual(json.loads(row)["order"], order)
                for arm in order:
                    slot = "a" if (arm == "A") != (stage == "confirm") else "b"
                    binary = self.out / f"slot-{slot}" / "native"
                    source = "base" if arm == "A" or stage == "noise" else "candidate"
                    self.assertEqual(calls.pop(0), f"{Path.cwd()}|{self.doc}|{binary}|{source}")
        self.assertEqual(result["confirmation"]["first"]["wins"], 10)
        self.assertFalse(list(self.out.glob("*/native")))

    def test_each_primary_must_meet_both_requirements_in_both_stages(self):
        def stage(wins, gain):
            return {"first": {"wins": 10, "gain_pct": 10},
                    "second": {"wins": wins, "gain_pct": gain}}

        noise = {name: {"variation_pct": 0} for name in ("first", "second")}
        for screen, confirm, passed in [
            ((3, 10), None, False), ((5, 1.99), None, False),
            ((4, 2), (7, 10), False), ((4, 2), (10, 1.99), False),
            ((4, 2), (8, 2), True),
        ]:
            with self.subTest(screen=screen, confirm=confirm):
                self.out = self.root / str((screen, confirm))
                stages = [noise, stage(*screen)]
                if confirm:
                    stages.append(stage(*confirm))
                with patch.object(pairs._Trial, "sample", side_effect=stages) as sample:
                    result = self.run_trial()
                self.assertEqual(sample.call_count, len(stages))
                self.assertEqual(result["passed"], passed)
                self.assertEqual(bool(result["confirmation"]), bool(confirm))

    def test_secondary_summary_groups_adjacent_paired_changes(self):
        # Three groups give gains of 10%, -5% and 0%, despite two large outliers.
        changes = [10, 10, -90, -5, -5, 80, 0, 20, 0]
        samples = []
        for i, change in enumerate(changes):
            values = ["first 100\nsecond 1\n", f"first {100 - change}\nsecond 1\n"]
            samples.extend(values[::-1] if i % 2 else values)
        with patch.object(subprocess, "check_output", side_effect=samples) as run:
            summary = pairs.measure_pairs(self.base, self.candidate, self.doc, self.out, 3, 3)
        self.assertEqual(run.call_count, 18)
        self.assertEqual(summary["first"], {
            "baseline": {"min": 100, "median": 100, "max": 100},
            "candidate": {"min": 20, "median": 100, "max": 190},
            "groups": 3, "group_size": 3, "wins": 1, "losses": 1, "ties": 1,
            "gain_pct": 0, "saving_seconds": 0, "variation_pct": 5,
        })

    def test_bad_readings_never_produce_a_positive_verdict(self):
        for i, bad in enumerate(["", "first 1", "first 1\nsecond 1\nextra 1",
                                 "first 1\nfirst 1\nsecond 1", "first 0\nsecond 1",
                                 "first -1\nsecond 1", "first nan\nsecond 1",
                                 "first inf\nsecond 1", "first 1 s\nsecond 1"]):
            self.out = self.root / str(i)
            with self.subTest(bad=bad), patch.object(subprocess, "check_output",
                    side_effect=["first 1\nsecond 2", bad]), self.assertRaises(ValueError):
                self.run_trial()
            self.assertFalse((self.out / "summary.json").exists())
            self.assertFalse(list(self.out.glob("*/native")))

    def test_failed_process_or_changed_binary_stops_the_run(self):
        self.candidate = self.executable("failed", "echo failed >&2; exit 7")
        with self.assertRaises(subprocess.CalledProcessError):
            pairs.measure_pairs(self.base, self.candidate, self.doc, self.out)
        self.assertEqual((self.out / "pairs.err").read_text().strip(), "failed")
        with self.assertRaises(FileExistsError):
            self.run_trial()
        self.candidate = self.executable("changed", """
            printf 'first 1\\nsecond 2\\n'
            echo '# changed' >> "$run/slot-a/native"
        """)
        with self.assertRaisesRegex(ValueError, "Executable copies"):
            pairs.measure_pairs(self.base, self.candidate, self.doc, self.root / "changed-out", 1)

    def test_invalid_design(self):
        for i, names in enumerate([[], ["first", "first"], ["missing"]]):
            with self.assertRaises(ValueError):
                pairs.run_pairs(self.base, self.candidate, self.doc, names, self.root / str(i))
        for invalid in ("", "```rbel example\n", "```rbel id=x example\n" * 2):
            self.doc.write_text(invalid)
            with self.assertRaises(ValueError):
                pairs.workloads(self.doc)
