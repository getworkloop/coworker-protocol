import subprocess
import sys
import tempfile
import argparse
import contextlib
import io
import unittest
from pathlib import Path

from regression import (
    HEAP,
    main,
    selected_sets,
    compare,
    load_baseline,
    save_baseline,
    summaries,
)


class RegressionTest(unittest.TestCase):
    def test_binary_selection(self):
        args = argparse.Namespace(standard=None, measured="meter", sets=None)
        self.assertEqual(selected_sets(args), HEAP)
        with tempfile.TemporaryDirectory() as d:
            out = Path(d) / "results"
            with (
                contextlib.redirect_stderr(io.StringIO()),
                self.assertRaises(SystemExit),
            ):
                main(
                    [str(out), "--standard", "plain", "--sets", "inputs", "heap-inputs"]
                )
            self.assertFalse(out.exists())

    def test_retained_after_clear(self):
        def sample(growth, clear):
            return {
                ("heap-retention", "keep/65535"): dict(
                    timeouts=0, growth_bytes=growth, clear_bytes=clear
                )
            }

        baseline = sample(165000000, -187000000)
        self.assertTrue(compare(baseline, sample(165000000, 0)))
        self.assertFalse(compare(baseline, sample(20000, -19000)))

    def test_limits(self):
        case = ("loops", "counter/0")
        base = {case: dict(ms=1, requested=300000, timeouts=0)}
        self.assertFalse(
            compare(base, {case: dict(ms=49, requested=1499999, timeouts=0)})
        )
        self.assertEqual(
            len(compare(base, {case: dict(ms=50, requested=1500000, timeouts=1)})), 3
        )
        self.assertTrue(compare(base, {}))
        self.assertFalse(compare({case: dict(timeouts=3)}, base))

    def test_timeout_requires_a_valid_batch_prefix(self):
        with tempfile.TemporaryDirectory() as d:
            folder = Path(d)

            def run(rows, series="grid"):
                path = folder / (series + ".tsv")
                path.write_text(
                    "pass\top\tx\tbatch\tms\tstatus\n"
                    + "".join(
                        f"{i}\tcount\t4097\t{batch}\t-\t{status}\n"
                        for i in (1, 2, 3)
                        for batch, status in rows
                    )
                )
                return summaries(folder, [series])[(series, "count/4097")]

            for rows in (
                [(1, "wrong"), (2, "timeout")],
                [(1, "timeout"), (2, "timeout")],
                [(2, "timeout")],
                [(1, "ok"), (1, "timeout")],
                [(1, "ok"), (2, "ok"), (3, "timeout")],
            ):
                with self.subTest(rows=rows), self.assertRaises(ValueError):
                    run(rows)
            for rows in ([(1, "timeout")], [(1, "ok"), (2, "timeout")]):
                self.assertEqual(run(rows), {"timeouts": 3})
            retention = [(i, "ok") for i in range(1, 18)] + [(18, "timeout")]
            self.assertEqual(run(retention, "heap-retention"), {"timeouts": 3})

    def test_blank_reply_is_a_mismatch_even_when_stderr_stays_open(self):
        with tempfile.TemporaryDirectory() as d:
            directory = Path(d)
            (directory / "tmp").mkdir()
            host = directory / "host"
            host.write_text(
                "#!/usr/bin/env python3\n"
                "print('ready', flush=True)\n"
                "input()\n"
                "print(flush=True)\n"
                "input()\n"
            )
            host.chmod(0o700)
            result = subprocess.run(
                [sys.executable, "-B", Path(__file__).resolve().with_name("suite.py"), host, "smoke"],
                cwd=directory, capture_output=True, text=True, timeout=20,
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("RuntimeError", result.stderr)
            self.assertIn("noop", result.stderr)
            self.assertNotIn("timeout", result.stdout)

    def test_missing_and_wrong(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "scalar.tsv"
            header = "pass\top\tx\tbatch\tms\tstatus\n"
            records = "".join(f"{i}\tdiv\t998\t1\t12\tok\n" for i in (1, 2))
            for last in ("", "3\tdiv\t998\t1\t10\twrong\n"):
                p.write_text(header + records + last)
                with self.assertRaises(ValueError):
                    summaries(Path(d), ["scalar"])
            p.write_text(header + records + "3\tdiv\t998\t1\t-\ttimeout\n")
            result = summaries(Path(d), ["scalar"])
            self.assertEqual(result[("scalar", "div/998")], dict(ms=12, timeouts=1))
            save_baseline(Path(d) / "reference.tsv", result)
            self.assertEqual(
                result, load_baseline(Path(d) / "reference.tsv", ["scalar"])
            )


if __name__ == "__main__":
    unittest.main()
