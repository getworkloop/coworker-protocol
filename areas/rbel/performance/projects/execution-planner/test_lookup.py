import unittest
from dataclasses import replace

from experiment import read
from lookup import ENTRIES, Lookup, derive, lookups, snapshot


LEFT, RIGHT, ROW = ("arg", 0), ("arg", 1), ("row", 0)


class OrderedLookup(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.env = snapshot()
        cls.plans = {name: derive(cls.env, name) for name in ENTRIES}

    def node(self, name):
        node, = lookups(self.plans[name])
        return node

    def test_membership_preserves_left_source_and_deduplication_order(self):
        check = Lookup(RIGHT, "value", "=", ROW, "exists", "until-match")
        self.assertEqual(self.plans["intersection"],
                         ("filter", ("bel/dedup", LEFT), check))
        self.assertEqual(self.plans["shared"],
                         ("bel/dedup", ("filter", LEFT, check)))
        self.assertEqual(self.plans["contains-value"], replace(check, probe=LEFT))

    def test_suffix_is_observable_outside_a_predicate(self):
        env = dict(self.env, tail=read("(lit clo nil (x xs) (bel/mem x xs))"))
        self.assertEqual(derive(env, "tail"), ("suffix", RIGHT, LEFT))

    def test_join_uses_outer_department_and_preserves_every_pair(self):
        matches = Lookup(RIGHT, "car", "=", ("cadr", ROW), "all", "full")
        self.assertEqual(self.node("offices"), replace(matches, probe=("cadr", LEFT)))
        pair = ("list", ("car", ROW), ("cadr", ("row", 1)))
        self.assertEqual(self.plans["locations"],
                         ("flatten", ("map", LEFT, ("map", matches, pair))))

    def test_group_count_keeps_order_of_first_keys(self):
        keys = ("bel/dedup", ("map", LEFT, ("cadr", ROW)))
        count = Lookup(LEFT, "cadr", "=", ROW, "count", "full")
        self.assertEqual(self.plans["counts"], ("map", keys, ("list", ROW, count)))

    def test_recursive_and_library_graph_search_agree(self):
        expected = ("cdr", Lookup(RIGHT, "car", "=", LEFT, "first", "until-match"))
        for name in ("neighbors", "adjacent"):
            self.assertEqual(self.plans[name], expected)

    def test_same_result_different_visits(self):
        first = Lookup(LEFT, "car", "id", ("literal", "open"), "first", "until-match")
        self.assertEqual(self.plans["oldest"], ("cadr", first))
        self.assertEqual(self.plans["next-name"], ("cadr", first))
        self.assertEqual(self.plans["pending-name"], ("cadr", replace(first, visits="full")))

    def test_renaming_and_changed_equality(self):
        env = {"lookup-row": read(
            "(lit clo nil (k data) (if (no data) nil (id (car (car data)) k) "
            "(cdr (car data)) (lookup-row k (cdr data))))")}
        self.assertEqual(derive(env, "lookup-row"),
                         ("cdr", replace(self.node("neighbors"), comparison="id")))

    def test_reject_effect_candidate_dependent_probe_and_wrong_step(self):
        for form in (
            "(lit clo nil (x) (do (pr x) (id (car x) (quote open))))",
            "(lit clo nil (x) (= (car x) (cadr x)))",
        ):
            with self.subTest(form=form), self.assertRaises(ValueError):
                derive(dict(self.env, waiting=read(form)), "next-name")
        skipped = read("(lit clo nil (xs) (if (no xs) nil (id (car (car xs)) (quote open)) "
                       "(cadr (car xs)) (oldest (cdr (cdr xs)))))")
        with self.assertRaises(ValueError):
            derive(dict(self.env, oldest=skipped), "oldest")


if __name__ == "__main__":
    unittest.main()
