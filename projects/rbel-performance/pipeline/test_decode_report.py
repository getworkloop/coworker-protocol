"""Exercise the offline decode report with synthetic five-sample records."""
from contextlib import redirect_stdout
from io import StringIO
import json
from pathlib import Path
import re
import sys
import tempfile
import unittest
from unittest.mock import patch

import experiment
from .common import MICRO, NOTIFICATION, PLAIN, PROJECT, SCHEMA
from .decode_report import GOALS, report
from .pairs import workloads
from .refresh import focus_path, read_focus


class DecodeReportTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.record = self.root / "baseline.json"
        self.raw = {d: focus_path(self.root, d) for d in (SCHEMA, PLAIN, MICRO, NOTIFICATION)}
        self.fixture({})

    def fixture(self, values):
        focus = {}
        for doc, path in self.raw.items():
            lines = [f"{key} {values.get(key, '0.001')}\n" for key in sorted(workloads(doc))]
            path.write_text("".join(lines) * 5)
            focus[str(doc)] = read_focus(self.root, doc)
        self.record.write_text(json.dumps(dict(commit="a" * 40, native_sha256="b" * 64, focus_seconds=focus)))

    def test_roadmap_section_one(self):
        text = (PROJECT / "roadmap.md").read_text()
        section = text.split("## 1. JSON decoding\n", 1)[1].split("\n## ", 1)[0]
        rows = re.findall(r"^\| `([^`]+)` \| [^|]+ \| ([^|]+) \|$", section, re.M)
        self.assertEqual(rows, [(key, rule) for _, key, rule in GOALS])
        self.assertEqual(len(set(key for key, _ in rows)), 9)

    def test_one_millisecond_and_case_membership(self):
        text = report(self.root)
        self.assertIn("1/9", text)
        self.assertEqual(text.count("| over |"), 8)
        self.assertRegex(text, r"notification .*≤1 \| met")
        self.assertIn("| json-decode-empty-object-schema |", text)
        self.assertNotIn("| json-decode-empty-object |", text)
        self.fixture({"json-decode-empty-object": "0.00001", "json-decode-notification": "0.0011"})
        self.assertIn("0/9", report(self.root))

    def test_comparison_precedes_rounding(self):
        self.fixture({"json-decode-true": "0.0009999999999", "json-decode-notification": "0.0010000000001"})
        text = report(self.root)
        self.assertRegex(text, r"json-decode-true \| 1\.000000 .* met")
        self.assertRegex(text, r"notification \| 1\.000000 .* over")
        self.assertIn("1/9", text)

    def test_missing_sample_and_missing_document(self):
        path = self.raw[NOTIFICATION]
        path.write_text("".join(path.read_text().splitlines(keepends=True)[:4]))
        with self.assertRaises(ValueError):
            report(self.root)
        path.rename(self.root / "withheld.txt")
        with self.assertRaises(FileNotFoundError):
            report(self.root)

    def test_duplicate_case_in_one_invocation(self):
        path = self.raw[MICRO]
        lines = path.read_text().splitlines(keepends=True)
        lines[1] = lines[0]
        path.write_text("".join(lines))
        with self.assertRaises(ValueError):
            report(self.root)

    def test_duplicate_and_missing_record_fields(self):
        raw = self.record.read_text()
        self.record.write_text('{"commit":"' + "a" * 40 + '",' + raw[1:])
        with self.assertRaisesRegex(ValueError, "Duplicate"):
            report(self.root)
        record = json.loads(raw)
        del record["focus_seconds"][str(MICRO)]["json-decode-empty-object-schema"]
        self.record.write_text(json.dumps(record))
        with self.assertRaisesRegex(ValueError, "Mismatched"):
            report(self.root)

    def test_changed_range_with_unchanged_median(self):
        path = self.raw[PLAIN]
        path.write_text(path.read_text().replace("0.001", "0.002", 1))
        with self.assertRaisesRegex(ValueError, "Mismatched"):
            report(self.root)

    def test_unfinished_refresh(self):
        self.record.rename(self.root / "baseline.json.partial")
        with self.assertRaises(FileNotFoundError):
            report(self.root)

    def test_missing_or_malformed_build_identity(self):
        saved = json.loads(self.record.read_text())
        for key, value in (("commit", "abcdef"), ("native_sha256", None)):
            self.record.write_text(json.dumps({**saved, key: value}))
            with self.subTest(key=key), self.assertRaisesRegex(ValueError, key):
                report(self.root)

    def test_read_only_command_and_separate_controls(self):
        self.fixture({"codex-thread-start-decode": "0.002", "codex-thread-start-decode-plain": "0.0005"})
        before = {p: p.read_bytes() for p in self.root.iterdir()}
        with (patch.object(sys, "argv", ["experiment", "decode-report", str(self.root)]),
              patch.object(experiment, "measurement_lock", side_effect=AssertionError),
              redirect_stdout(StringIO()) as output):
            self.assertEqual(experiment.main(), 0)
        self.assertEqual(before, {p: p.read_bytes() for p in self.root.iterdir()})
        text = output.getvalue()
        for item in ("a" * 40, "b" * 64, "| Schema | 2.000000", "| Plain | 0.500000", "1/9"):
            self.assertIn(item, text)
