"""Compare both plans to the original programs in RBel's example runner."""
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
import unittest

from experiment import HERE, ROOT, read
from lookup import ENTRIES, Lookup, derive, snapshot
from physical import candidates


def render(x):
    if not isinstance(x, tuple):
        return str(x)
    return "(" + " ".join(map(render, x)) + ")" if x else "nil"


def values(x):
    if isinstance(x, tuple):
        return tuple(map(values, x))
    return () if x == "nil" else x


class PhysicalPlans(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        env = snapshot()
        cls.trees = {name: derive(env, name) for name in ENTRIES}

    def test_agreement_with_rbel(self):
        examples = [
            (("intersection", "shared"), "((b a b nil x) (nil a a b))"),
            (("intersection", "shared"), "((x y z a b) (a b c d e f))"),
            (("shared",), "(((a) (b) (a)) ((a)))"),
            (("contains-value",), "(nil (a nil))"),
            (("contains-value",), "(x (a b))"),
            (("locations",), "(((dan ops) (pat hr) (sam ops)) ((ops ny) (dev sf) (ops la) (ops la)))"),
            (("locations",), "(((dan ops)) nil)"),
            (("offices",), "((pat hr) ((ops ny)))"),
            (("counts",), "(((dan ops) (pat hr) (sam ops)))"),
            (("counts",), "(nil)"),
            (("neighbors", "adjacent"), "(a ((a b c) (a x) (b d)))"),
            (("neighbors", "adjacent"), "(z ((a b)))"),
            (("oldest", "next-name", "pending-name"), "(((done a) (open b) (open c)))"),
            (("oldest", "next-name", "pending-name"), "(((done a)))"),
        ]
        checks = ["```rbel example=physical",
                  f'(do (load "~@/{HERE.relative_to(ROOT)}/corpus.rbel.md") t)\n=> t']
        for names, text in examples:
            args = values(read(text))
            for name in names:
                scan, index, adaptive = candidates(self.trees[name], pure_total=True)
                expected, _ = scan.run(*args)
                self.assertEqual(index.run(*args)[0], expected, (name, text))
                self.assertEqual(adaptive.run(*args)[0], expected, (name, text))
                inputs = " ".join("'" + render(arg) for arg in args)
                checks.append(f"({name} {inputs})\n=> {render(expected)}")
        checks.append("```")
        with TemporaryDirectory(dir=ROOT / "tmp") as directory:
            # The test file stays below the RBel source root.
            path = Path(directory) / "test-physical.rbel.md"
            path.write_text("\n\n".join(checks) + "\n")
            subprocess.run([ROOT / "coworkers/bin/rbel", "test",
                            f"~@/{path.relative_to(ROOT)}#physical"], cwd=ROOT, check=True)

    def test_identity_and_original_objects(self):
        a, b = tuple(["same"]), tuple(["same"])
        self.assertIsNot(a, b)
        for plan in candidates(self.trees["intersection"], pure_total=True):
            result, _ = plan.run((a, b), (b,))
            self.assertIs(result[0], a)
        for cmp, expected in [("id", b), ("=", a)]:
            node = Lookup(("arg", 0), "value", cmp, ("arg", 1), "first", "until-match")
            for plan in candidates(node, pure_total=True):
                self.assertIs(plan.run((a, b), b)[0], expected)

    def test_visits_and_permission_to_index(self):
        rows = (("open", "a"), ("open", "b"))
        for name, visits in (("pending-name", 2), ("oldest", 1)):
            scan, = candidates(self.trees[name])
            self.assertEqual(scan.strategy, "scan")
            self.assertEqual(scan.run(rows)[1].scanned, visits)

    def test_build_once_per_call_including_no_demand(self):
        scan, index, adaptive = candidates(self.trees["shared"], pure_total=True)
        left = ("z", "x", "y")
        right = ("a", "b", "c", "d")
        self.assertEqual(scan.run(left, right)[1].scanned, 12)
        self.assertEqual(index.run(left, right)[1].built, 4)
        self.assertEqual(index.run((), right)[1].built, 0)
        self.assertEqual(adaptive.run((), right)[1].built, 0)
        self.assertEqual(index.run(left, ("z",))[0], ("z",))

    def test_same_size_different_depth_and_reset(self):
        scan, _, adaptive = candidates(self.trees["intersection"], pure_total=True)
        data = tuple(f"k{i}" for i in range(1024))
        for probes, start, scanned in (
            (data[-8:], 2, 1017),
            (data[:8], None, 36),
            (data[:8] + data[-8:], 10, 36 + 1017),
            (data[-1:], None, 1024),
            ((), None, 0),
        ):
            with self.subTest(probes=probes):
                result, work = adaptive.run(probes, data)
                self.assertEqual(result, scan.run(probes, data)[0])
                self.assertEqual(work.indexed_from, start)
                self.assertEqual(work.scanned, scanned)
                self.assertEqual(work.built, len(data) if start else 0)
                if start:
                    self.assertGreater(work.estimated_scan, work.estimated_index)

    def test_full_visits_and_actual_remaining_demand(self):
        scan, _, adaptive = candidates(self.trees["counts"], pure_total=True)
        rows = tuple(("employee", k) for k in ("a", "b", "c", "d", "a"))
        result, work = adaptive.run(rows)
        self.assertEqual(result, scan.run(rows)[0])
        self.assertEqual(work.probes, 4)
        self.assertEqual(work.indexed_from, 1)
        self.assertEqual(work.estimated_scan, 20)
        # One distinct key means just one lookup regardless of row count.
        self.assertIsNone(adaptive.run(rows[:1] * 100)[1].indexed_from)

    def test_status_changes_between_calls(self):
        for plan in candidates(self.trees["next-name"], pure_total=True):
            states = [("open", "open"), ("done", "open"), ("done", "done"), ("open", "done")]
            self.assertEqual([plan.run(((a, "a"), (b, "b")))[0] for a, b in states],
                             ["a", "b", (), "a"])


if __name__ == "__main__":
    unittest.main()
