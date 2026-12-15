import unittest

from benchmark import evaluate, fixtures
from prepare import candidate_catalog


class Benchmark(unittest.TestCase):
    def test_fixtures(self):
        self.assertEqual(len(fixtures(candidate_catalog("HEAD"))), 30)

    def test_decisions(self):
        catalog = [dict(name=k, ref="~@/a#" + k, description=k, example="t") for k in "ab"]

        def score(choices):
            def send(payload):
                self.assertEqual(payload["state"], {"diff": "change"})
                return {"answers": {f"test_{i}": dict(type="choice", choice=c)
                                    for i, c in enumerate(choices)}}
            return evaluate(catalog, "change", "~@/a#a", send)["outcome"]

        self.assertEqual(score(["skip", "run"]), "skipped")
        self.assertEqual(score(["uncertain", "skip"]), "kept")
        self.assertEqual(score(["run", "run"]), "full")
        self.assertEqual(score(["run"]), "fallback")
