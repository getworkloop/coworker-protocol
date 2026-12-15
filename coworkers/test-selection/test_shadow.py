from threading import Barrier
import unittest

from unittest.mock import patch

from prepare import api, revisions
from shadow import test_context as example_context, predict, read_examples, read_suite, score, SMOKE

LOG = """running 3 tests
test example::first ... ok
test example::second ... FAILED
test example::third ... ignored

test result: FAILED. 1 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 2.35s
"""


def skip(payload):
    return {"answers": {k: {"type": "choice", "choice": "skip"}
                        for k in payload["questions"]}, "usage": {"cost": 0.01}}


class Trial(unittest.TestCase):
    def test_capture_colored_job_logs_across_gh_versions(self):
        log = b"\x1b[32mok\x1b[0m"
        for help_text in (b"", b"--allow-escape-sequences"):
            with patch("prepare.subprocess.check_output", side_effect=[help_text, log]) as run:
                self.assertEqual(api("jobs/42/logs"), log)
                self.assertEqual("--allow-escape-sequences" in run.call_args.args[0], bool(help_text))
        with patch("prepare.subprocess.check_output", return_value=b"{}") as run:
            api("runs/42")
            run.assert_called_once()
            self.assertNotIn("--allow-escape-sequences", run.call_args.args[0])

    def test_split_diagnostic_bytes_do_not_hide_failures(self):
        raw = LOG.encode().replace(b"test example::second", b"\xcetest example::second") + b"\xbb"
        self.assertEqual(read_suite(raw.decode(errors="replace")), read_suite(LOG))
        with self.assertRaises(ValueError):
            read_suite(LOG.replace("example::second", "example::first"))

    def test_results_not_sent(self):
        results, seconds = read_suite(LOG)
        self.assertEqual(seconds, 2.35)
        self.assertEqual(len(results), 2)
        calls = []

        def send(payload):
            calls.append(payload)
            return skip(payload)

        plan = predict("patch", results.keys(), send)
        predict("patch", reversed(list(results)), send)
        self.assertEqual(calls[0], calls[1])
        self.assertEqual(calls[0]["state"], {"diff": "patch"})
        self.assertNotIn("FAILED", str(calls))
        self.assertEqual(score(results, plan), ([], ["example::second"]))

    def test_catalog_only_enriches_unique_matches(self):
        calls = []
        catalog = [dict(name="check-one", description="Unicode", example="λ", result="FAILED"),
                   dict(name="other", description="ambiguous", example="hidden")]
        names = ["a::check_one", "b::other", "c::other"]
        plan = predict("patch", names, lambda payload: calls.append(payload) or skip(payload), catalog)
        self.assertEqual(sorted(plan["choices"]), names)
        questions = calls[0]["questions"]
        self.assertIn("Unicode\nλ", questions["test_0"]["instructions"])
        self.assertNotIn("hidden", str(calls))
        self.assertNotIn("FAILED", str(calls))

    def test_repeated_names_use_document_refs(self):
        catalog = [dict(name="same", ref=f"~@/{doc}.rbel.md#same", description=doc, example="t")
                   for doc in ("first", "second")]
        refs = [case["ref"] for case in catalog]
        self.assertEqual(example_context(catalog, refs),
                         {refs[0]: "first\nt", refs[1]: "second\nt"})
        self.assertEqual(example_context(catalog, ["native::same"]), {})

    def test_standalone_run_must_match_catalog(self):
        catalog = [{"ref": "live-case"}, {"ref": "second"}]
        log = ("test live-case ... ok (1.25 ms)\ntest second ... FAILED (2.75 ms)\n"
               "1 passed, 1 failed\n")
        self.assertEqual(read_examples(log, catalog),
                         ({"live-case": "ok", "second": "FAILED"}, 0.004))
        for invalid in (log + log, log.split("\n", 1)[1], log.replace("second", "wrong")):
            with self.assertRaises(ValueError):
                read_examples(invalid, catalog)

    def test_parallel_batches(self):
        barrier = Barrier(2, timeout=5)

        def send(payload):
            barrier.wait()
            return skip(payload)

        names = [f"name{i}" for i in range(65)]
        plan = predict("patch", names, send)
        self.assertEqual(set(plan["choices"]), set(names))
        self.assertEqual(plan["cost"], 0.02)

    def test_keep_uncertain_run_and_smoke(self):
        smoke = "module::" + sorted(SMOKE)[0]
        choices = {"a": "uncertain", "b": "run", "c": "skip", smoke: "skip"}
        self.assertEqual(score(dict.fromkeys(choices, "ok"),
                               dict(choices=choices, fallback=None)), (["a", "b", smoke], []))

    def test_bad_or_unavailable_batch_keeps_everything(self):
        def unavailable(_):
            raise TimeoutError

        def partial(payload):
            return skip(payload) if len(payload["questions"]) > 1 else {"answers": {}}

        results = {f"test{i}": "FAILED" for i in range(65)}
        for send in (None, unavailable, partial, lambda _: {"answers": None}):
            plan = predict("diff", results, send)
            self.assertTrue(plan["fallback"])
            self.assertEqual(score(results, plan), (sorted(results), []))
        self.assertEqual(predict("x" * 96001, results, skip)["requests"], 0)

    def test_reject_bad_logs(self):
        for log in (LOG[:-10], LOG + LOG, LOG.replace("first", "second"),
                    LOG.replace("1 failed", "0 failed"), LOG.replace("0 filtered", "2 filtered")):
            with self.assertRaises(ValueError):
                read_suite(log)

    def test_pick_needs_no_results(self):
        import json
        import tempfile
        from pathlib import Path
        from shadow import main

        with tempfile.TemporaryDirectory() as d:
            folder = Path(d)
            catalog, diff, output = [folder / name for name in ("catalog", "diff", "plan")]
            refs = ["~@/tests.md#one", "~@/tests.md#two"]
            catalog.write_text(json.dumps([dict(ref=ref, name=ref.split("#")[1],
                                                description="check", example="t") for ref in refs]))
            diff.write_text("example change")
            argv = ["shadow.py", "--pick", "--catalog", str(catalog), str(diff), "--output", str(output)]
            with patch("sys.argv", argv), patch("builtins.print"):
                main()
                self.assertEqual(json.loads(output.read_text())["selected"], refs)
                argv.append("--live")
                with patch.dict("os.environ", OPENROUTER_API_KEY="fixture"), patch("shadow.decide", skip):
                    main()
                self.assertEqual(json.loads(output.read_text())["selected"], [])

    def test_mixed_catalog_and_batch(self):
        import json
        import tempfile
        from pathlib import Path
        from prepare import extract_suite
        from shadow import select

        smoke = "~@/areas/rbel/test-native.rbel.md#native-" + sorted(SMOKE)[0].replace("_", "-")
        regular = "~@/areas/rbel/test-language.rbel.md#branch"
        refs = [smoke, regular]
        catalog = [dict(ref=ref, name=ref.split("#")[1], description="Check", example="t") for ref in refs]
        lines = ["RBEL_CASE " + json.dumps(case) for case in catalog] + [
            f"test {smoke} ... ok (batch)", "batch time: 350.00 ms",
            f"test {regular} ... FAILED (1.00 ms)", "1 passed, 1 failed"]
        log = "".join("2026-12-15T12:32:01.1111111Z " + line + "\n" for line in lines)
        with tempfile.TemporaryDirectory() as d:
            extract_suite(log.encode(), Path(d))
            self.assertEqual(json.loads((Path(d) / "catalog.json").read_text()), catalog)
            suite = (Path(d) / "suite.log").read_text()
        results, seconds = read_examples(suite, catalog)
        self.assertEqual(seconds, .351)
        plan = predict("diff", refs, skip, catalog)
        self.assertEqual(select(refs, plan), [smoke])
        self.assertEqual(score(results, plan), ([smoke], [regular]))
        self.assertEqual(select(refs, predict("diff", refs, None, catalog)), sorted(refs))
        for bad in (suite.replace("batch time:", "missing:"), suite + "batch time: 3 ms\n",
                    suite.replace(regular, smoke)):
            with self.assertRaises(ValueError):
                read_examples(bad, catalog)

    def test_exact_merge(self):
        head, base, merge = "a"*40, "b"*40, "c"*40
        log = (f"HEAD is now at ccccccc Merge {head} into {base}\n"
               f"git log -1 --format=%H\nTIME {merge}\n")
        self.assertEqual(revisions(log, head), (base, merge))
        with self.assertRaises(ValueError):
            revisions(log, base)
