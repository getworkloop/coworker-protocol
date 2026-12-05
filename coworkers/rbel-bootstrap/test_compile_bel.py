import unittest
from unittest.mock import patch

import compile_bel

from compile_bel import lower_symbol_tree_scan, parse, tokens


class SymbolTreeScanTests(unittest.TestCase):
    def test_reader_quote_must_resolve_outside_the_parameter_scope(self):
        helper = "host-pattern-contains"
        for needle, tree in [("name", "tree"), ("quote", "tree"), ("name", "quote")]:
            with self.subTest(needle=needle, tree=tree):
                source = f"""(if (id {needle} {tree}) t
                                 (id (type {tree}) 'pair)
                                 (if ({helper} {needle} (car {tree}))
                                     t
                                     ({helper} {needle} (cdr {tree}))))"""
                body = parse(iter(tokens(source)))
                code = lower_symbol_tree_scan(helper, [needle, tree], body)
                self.assertEqual(bool(code), "quote" not in (needle, tree))


class SomePredicateTests(unittest.TestCase):
    def test_alternate_effective_no_has_no_optional_some_entry(self):
        definitions = [
            (name, params, "x" if name == "no" else body)
            for name, params, body in compile_bel.read_defs()
        ]
        self.assertIn(("no", ["x"], "x"), definitions)
        with patch.object(compile_bel, "read_defs", return_value=iter(definitions)):
            emitted = compile_bel.render()
        self.assertIn('("no", (1, 1), "(x)", "x"', emitted)
        self.assertNotIn("try_some_no_one", emitted)

if __name__ == "__main__":
    unittest.main()
