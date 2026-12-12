import unittest
import tempfile
import shutil
import re
from pathlib import Path
from unittest.mock import patch

import compile_bel

from compile_bel import lower_symbol_tree_scan, parse, tokens


class BorrowedIdentityTests(unittest.TestCase):
    def test_only_borrow_heads_of_evaluated_slots(self):
        lower = compile_bel.Lower("probe", ["key", "rows"])
        def test(source):
            return lower.test(parse(iter(tokens(source))), lower.params)
        self.assertEqual(test("(id key (car (car rows)))"), "identical_nested_head(&v_0, &v_1)?")
        self.assertNotIn("identical_nested_head", test("(id (car key) (car (car rows)))"))
        self.assertNotIn("identical_nested_head", test("(id key (car (car (cdr rows))))"))


class PrinterImageSourceTests(unittest.TestCase):
    def test_changed_dispatch_disables_specialized_dispatch(self):
        self.assertTrue(compile_bel.canonical_dispatch_source())
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            destination = root / "areas/rbel/bootstrap-dispatch.bel"
            destination.parent.mkdir(parents=True)
            shutil.copyfile(compile_bel.root / "areas/rbel/bootstrap-dispatch.bel", destination)
            with patch.object(compile_bel, "root", root):
                self.assertTrue(compile_bel.canonical_dispatch_source())
                with destination.open("a") as stream:
                    stream.write("\n; changed dispatcher\n")
                self.assertFalse(compile_bel.canonical_dispatch_source())
        with patch.object(compile_bel, "canonical_dispatch_source", return_value=False):
            output = compile_bel.render()
        entry = next(line for line in output.splitlines() if line.startswith('    ("applylit", (6, 6),'))
        self.assertIn(", None, true, &[], Some(canonical_builtin_dispatch)", entry)
    def test_embedded_startup_sources_are_in_the_certificate(self):
        bootstrap = compile_bel.root / "coworkers/rbel-bootstrap"
        for name in ("source.rs", "base.rs", "document.rs"):
            source = bootstrap / name
            for relative in re.findall(r'include_str!\("([^"\n]+)"\)', source.read_text()):
                path = (source.parent / relative).resolve()
                if path.is_file():
                    self.assertIn(str(path.relative_to(compile_bel.root)), compile_bel.PRS_IMAGE_SOURCES)

    def test_changed_startup_source_disables_serializer_certification(self):
        self.assertTrue(compile_bel.canonical_prs_image_sources())
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for name in compile_bel.PRS_IMAGE_SOURCES:
                dest = root / name
                dest.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(compile_bel.root / name, dest)
            with patch.object(compile_bel, "root", root):
                self.assertTrue(compile_bel.canonical_prs_image_sources())
                with (root / "areas/rbel/bootstrap-io.bel").open("a") as stream:
                    stream.write("\n(set presc nil)\n")
                self.assertFalse(compile_bel.canonical_prs_image_sources())
                (root / "areas/rbel/bootstrap-io.bel").unlink()
                self.assertFalse(compile_bel.canonical_prs_image_sources())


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


class FreshSimpleFnProofTests(unittest.TestCase):
    def test_direct_shape_requires_the_resolved_optimizer_body(self):
        self.assertIn("const CANONICAL_SIMPLE_FN_SOURCE: bool = true;", compile_bel.render())
        read = compile_bel.read_optimizer_helper

        def altered(name, file="bootstrap-optimizer.bel"):
            parameters, body = read(name, file)
            return (parameters, "nil") if name == "bootstrap-simple-fn-expansion" else (parameters, body)

        with patch.object(compile_bel, "read_optimizer_helper", side_effect=altered):
            compiled = compile_bel.render()
        self.assertIn("const CANONICAL_SIMPLE_FN_SOURCE: bool = false;", compiled)


if __name__ == "__main__":
    unittest.main()
