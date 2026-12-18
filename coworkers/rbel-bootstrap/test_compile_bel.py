import unittest
from io import StringIO
import tempfile
import shutil
import re
from pathlib import Path
from unittest.mock import patch

import compile_bel

from compile_bel import lower_symbol_tree_scan, parse, tokens


class PredicateNameTests(unittest.TestCase):
    def test_rust_function_keeps_rbel_predicate_name_in_dispatch_table(self):
        compiled = compile_bel.render()
        name = "bootstrap-parameter-list?"
        rust_name = compile_bel.call_name(name)
        self.assertRegex(rust_name, r"^[a-zA-Z_][a-zA-Z_0-9]*$")
        self.assertIn(f"fn {rust_name}(", compiled)
        self.assertIn(f'"{name}"', compiled)


class CanonicalBindingTests(unittest.TestCase):
    def test_only_project_verified_fresh_expansions(self):
        compiled = compile_bel.render()
        generated = compiled.split("fn canonical_binding_result(", 1)[1].split("\n}", 1)[0]
        self.assertIn("return Ok(Some([", generated)
        self.assertIn("rbel_copy_expansion_spine(", generated)
        self.assertIn("fn rbel_expand_canonical_macro(", compiled)

        original = compile_bel.read_optimizer_helper
        for target, old, new in [
            ("rbel/expand-canonical-macro", "'bel/fn", "'changed"),
            ("rbel/expand-canonical-macro", "'let", "'changed"),
            ("rbel/expand-canonical-macro", ["cadr", "parms"], ["car", "parms"]),
            ("rbel/copy-expansion-spine", "nil", "t"),
            ("rbel/expansion-reverse", ["car", "xs"], ["cdr", "xs"]),
        ]:
            def read(name, file):
                parameters, body = original(name, file)
                if name == target:
                    body = compile_bel.replace_form(body, old, new)
                return parameters, body

            with self.subTest(target=target, old=old), patch.object(compile_bel, "read_optimizer_helper", side_effect=read):
                fallback = "\n".join(compile_bel.lower_canonical_binding())
                self.assertIn("Ok(None)", fallback)
                self.assertNotIn("Ok(Some(", fallback)


class UnaryReadTests(unittest.TestCase):
    def test_requires_pure_bounded_fixed_arity(self):
        source = lambda text: parse(iter(tokens(text)))
        read = compile_bel.unary_read
        for text in ["(id x nil)", "(car (cdr x))", "(id (type x) (type nil))"]:
            self.assertTrue(read(["x"], source(text)))
        for text in ["(xar x nil)", "(id x y)", "(x)", "(car x nil)", "(id x)",
                     "(car (car (car (car (car x)))))", "(car (quote x))", "(car (join x nil))"]:
            self.assertFalse(read(["x"], source(text)))
        for params in [["x", "y"], "x", ["nil"], ["id"], [["x"]]]:
            self.assertFalse(read(params, source("(id x nil)")))

    def test_only_certified_entries_are_exported(self):
        generated = compile_bel.render()
        reads = generated.split("const PRIVATE_READS:", 1)[1].split("];", 1)[0]
        for name in ["no", "cadr", "cddr"]:
            self.assertIn(f"({name}_unary_read, {name}),", reads)
        self.assertNotIn("eval", reads)
        self.assertNotIn("proper", reads)
        self.assertNotIn("get", reads)


class BoundedPairFoldTests(unittest.TestCase):
    def test_fold_keeps_only_a_sealed_projection(self):
        source = next((params, body) for name, params, body in compile_bel.read_defs()
                      if name == "bootstrap-expand-if")
        params, body = source
        lower = compile_bel.Lower("bootstrap-expand-if", params)
        direct = "\n".join(lower.render(body))
        self.assertIn("args.chunks_exact(2)", direct)
        self.assertNotIn("list(args.iter().cloned())", direct)
        for replacement in [params, ["cdr", params], ["car", ["cdr", params]]]:
            altered = [*body[:3], [*body[3][:2], replacement, body[3][3]]]
            self.assertIsNone(lower.bounded_pair_fold(altered))


class BorrowedIdentityTests(unittest.TestCase):
    def test_only_borrow_heads_of_evaluated_slots(self):
        lower = compile_bel.Lower("probe", ["key", "rows"])
        def test(source):
            return lower.test(parse(iter(tokens(source))), lower.params)
        self.assertEqual(test("(id key (car (car rows)))"), "identical_nested_head(&v_0, &v_1)?")
        self.assertNotIn("identical_nested_head", test("(id (car key) (car (car rows)))"))
        self.assertNotIn("identical_nested_head", test("(id key (car (car (cdr rows))))"))


class HandoffTests(unittest.TestCase):
    def test_effective_dependencies_and_machine_forwarding(self):
        definitions = list(compile_bel.read_defs())
        for name, body in [("no", "x"), ("evmark", ["mev", "s", "r", "m"]),
                           ("mev", ["ev", "s", "r", "machine"])]:
            changed = [(key, params, body if key == name else original) for key, params, original in definitions]
            with self.subTest(name=name), patch.object(compile_bel, "read_defs", return_value=iter(changed)):
                output = compile_bel.render()
                self.assertIn("const HANDOFF: Option<handoff::Entries> = None;", output)
                self.assertNotIn("fn handoff_ev(", output)
        output = compile_bel.render()
        self.assertIn("fn handoff_ev(", output)
        self.assertIn("Transfer::Operation(", output)
        self.assertIn("Transfer::Invoke(", output)
        lower = compile_bel.Lower("ev", ["s", "r"], handoff=True)
        with self.assertRaises(AssertionError):
            lower.render(["mev", "s", "r", "nil"])


class BorrowedInspectionTests(unittest.TestCase):
    def test_alternate_effective_helpers_restore_owned_calls_and_frames(self):
        definitions = list(compile_bel.read_defs())
        for changed, replacement in (("no", "x"), ("atom", "t")):
            with self.subTest(changed=changed):
                altered = [(name, params, replacement if name == changed else body)
                           for name, params, body in definitions]
                with patch.object(compile_bel, "read_defs", return_value=iter(altered)):
                    output = compile_bel.render()
                self.assertIn(f'("{changed}", (1, 1), "(x)", "{replacement}"', output)
                for name in compile_bel.borrowed_tests:
                    self.assertNotRegex(output, rf"\b{compile_bel.call_name(name)}_predicate\(")
                for name in ("ev", "mev", "bootstrap_global_cell"):
                    body = output.split(f"\nfn {name}(", 1)[1].split("\n}", 1)[0]
                    self.assertIn("let mut v_0 = args[0].clone();", body)
                    if name == "ev":
                        self.assertIn("literal(evaluator, &", body)
        # A declined render must not suppress inspection in the next image.
        canonical = compile_bel.render()
        self.assertIn("fn literal_predicate(", canonical)
        self.assertIn("if literal_predicate(evaluator, &", canonical)

    def test_only_slot_tests_take_the_borrowed_entry(self):
        lower = compile_bel.Lower("probe", ["x"])
        self.assertEqual(lower.test(["literal", "x"], lower.params), "literal_predicate(evaluator, &v_0)?")
        self.assertNotIn("literal_predicate", lower.expr(["literal", "x"], lower.params))
        self.assertNotIn("literal_predicate", lower.test(["literal", ["car", "x"]], lower.params))

    def test_non_tail_and_changed_cursor_walks_are_not_unrolled(self):
        for source in ["(if (no x) t (proper (car x)))", "(if (proper (cdr x)) t nil)"]:
            lower = compile_bel.Lower("proper", ["x"])
            with self.assertRaises((AssertionError, ValueError)):
                lower.inspection(parse(iter(tokens(source))))

    def test_effectful_operands_cannot_be_borrowed_as_projections(self):
        lower = compile_bel.Lower("ev", ["x"])
        with self.assertRaises(AssertionError):
            lower.borrowed_fields([["car", "x"], ["coin", "x"]], lower.params, 1)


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

    def test_bundled_sources_enable_startup_image_optimizations(self):
        with patch("sys.stderr", new_callable=StringIO) as diagnostics:
            compiled = compile_bel.render()
        self.assertTrue("const CANONICAL_PRS_IMAGE_SOURCES: bool = true;" in compiled,
                        diagnostics.getvalue())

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
                with patch("sys.stderr", new_callable=StringIO) as diagnostics:
                    self.assertFalse(compile_bel.canonical_prs_image_sources())
                    self.assertIn("areas/rbel/bootstrap-io.bel", diagnostics.getvalue())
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
        self.assertIn("const PRIVATE_PREDICATE: Option<(Native, Native)> = None;", emitted)

    def test_private_loop_needs_the_same_tail_call_and_suffix_return(self):
        original = compile_bel.read_active_reference
        self.assertIn("Some((try_some_no_one, try_binary_equal))", compile_bel.render())
        for text in ("(if (no xs) nil (f (car xs)) t (some f (cdr xs)))",
                     "(if (no xs) nil (f (car xs)) xs (some f xs))"):
            changed = parse(iter(tokens(text)))
            def definition(name):
                return (["f", "xs"], changed) if name == "some" else original(name)
            with patch.object(compile_bel, "read_active_reference", side_effect=definition):
                emitted = compile_bel.render()
            self.assertIn("const PRIVATE_PREDICATE: Option<(Native, Native)> = None;", emitted)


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
