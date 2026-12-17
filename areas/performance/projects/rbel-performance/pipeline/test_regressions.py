"""Exercise materiality boundaries and read-only replay of saved repeat pairs."""
import json
from pathlib import Path
import tempfile
import unittest

from . import regressions as policy
from .common import digest, save
from .pairs import _summarize
from .reassess import replay_repeats


class RegressionTest(unittest.TestCase):
    def test_cutoffs_use_both_unrounded_medians(self):
        for before, after, outcome in (
            (5e-6, 5.5e-6, "clear"),
            (1e-6, 1.499999e-6, "review"),
            (1e-6, 1.5e-6, "block"),
            (1e-6, 1.500001e-6, "block"),
            (1e-3, 1.01e-3, "clear"),
            (1e-6, 0.5e-6, "clear"),
        ):
            with self.subTest(before=before, after=after):
                rows = [{"A": {"k": before}, "B": {"k": after}}] * 10
                result = policy.assess({"doc": {"k": _summarize(rows, "k", 1)}})
                self.assertEqual(bool(result["findings"]), outcome != "clear")
                self.assertEqual(bool(result["unresolved"]), outcome == "block")

    def test_new_sibling_and_unmapped_cases_remain_blocking(self):
        rows = {"original": dict(gain_pct=2, saving_seconds=1e-7),
                "sibling": dict(gain_pct=-11, saving_seconds=-5e-7)}
        result = policy.assess({"doc": rows}, ["startup"])
        self.assertEqual(result["unresolved"], ["startup", "doc / sibling"])
        self.assertEqual(result["findings"][0]["added_ns"], 500)
        for field in ("gain_pct", "saving_seconds"):
            bad = dict(rows["sibling"], **{field: float("nan")})
            with self.assertRaises(ValueError):
                policy.assess({"doc": {"case": bad}})

    def test_replay_requires_all_siblings_matching_inputs_and_alternation(self):
        with tempfile.TemporaryDirectory() as directory:
            source = Path(directory)
            document = source / "bench.rbel.md"
            document.write_text("```rbel example id=a\n```\n```rbel example id=b\n```\n")
            path = str(document)
            root = source / "repeat/0"
            root.mkdir(parents=True)
            save(root / "inputs.json", dict(base="old", candidate="new", document=digest(document)))
            rows = [dict(order="BA" if i % 2 else "AB", A=dict(a=1e-6, b=1e-6),
                         B=dict(a=1e-6, b=1.5e-6)) for i in range(10)]
            saved = {key: _summarize(rows, key, 1) for key in ("a", "b")}
            saved["b"]["saving_seconds"] = 1e-6 - 1.5e-6  # legacy subtraction
            record = dict(native_sha256="new", recheck=dict(measurements={path: saved}))

            def replay(data, base="old"):
                (root / "pairs.jsonl").write_text("".join(json.dumps(row) + "\n" for row in data))
                return replay_repeats(source, record, base, {path: {"a"}})

            self.assertEqual(policy.assess(replay(rows))["unresolved"], [path + " / b"])
            with self.assertRaisesRegex(ValueError, "inputs"):
                replay(rows, "wrong")
            for bad in (rows[:-1], rows[::-1], [dict(rows[0], B={"a": 1e-6})] + rows[1:],
                        [dict(rows[0], B=dict(a=2e-6, b=1.5e-6))] + rows[1:]):
                with self.assertRaises(ValueError):
                    replay(bad)
