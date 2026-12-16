import unittest

from experiment import PROGRAMS, derive, read, snapshot


PLAN = ("take", 10, ("project", "address", ("select", "flag", "input")))


def replace(tree, old, new):
    if tree == old:
        return new
    if isinstance(tree, tuple):
        return tuple(replace(x, old, new) for x in tree)
    return tree


class PlannerExperiment(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.env, cls.results = snapshot()

    def test_ordinary_evaluation(self):
        expected = ["nil", "nil", ("a", "a", "c"), tuple("abcdefghij")]
        self.assertEqual(self.results, [row for row in expected for _ in PROGRAMS])

    def test_common_plan(self):
        for name in PROGRAMS:
            with self.subTest(name=name):
                self.assertEqual(derive(self.env, name), PLAN)

    def test_renamed_recursion_and_parameters(self):
        body = replace(self.env["collect"], "collect", "gather")
        body = replace(body, "rows", "people")
        env = {"gather": body, "start": replace(self.env["walk"], "collect", "gather"),
               "active?": self.env["active?"], "email": self.env["email"],
               "first": self.env["first"], "rest": self.env["rest"]}
        self.assertEqual(derive(env, "start"), PLAN)

    def test_counting_inactive_rows_changes_the_computation(self):
        wrong = replace(self.env["collect"], read("(collect (rest rows) remaining)"),
                        read("(collect (rest rows) (- remaining 1))"))
        with self.assertRaises(ValueError):
            derive(dict(self.env, collect=wrong), "walk")

    def test_redefined_projection_with_effect(self):
        effect = read("(lit clo nil (row) (do (pr row) (first (rest row))))")
        for name in PROGRAMS:
            with self.subTest(name=name), self.assertRaises(ValueError):
                derive(dict(self.env, email=effect), name)

    def test_different_limit(self):
        env = dict(self.env, shortlist=replace(self.env["shortlist"], "10", "5"))
        self.assertEqual(derive(env, "shortlist"), ("take", 5, PLAN[2]))


if __name__ == "__main__":
    unittest.main()
