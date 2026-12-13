import unittest
import tempfile
import shutil
import re
from pathlib import Path
from unittest.mock import patch

import compile_bel

from compile_bel import lower_symbol_tree_scan, parse, tokens


class CanonicalBindingTests(unittest.TestCase):
    def test_only_project_verified_fresh_expansions(self):
        compiled = compile_bel.render()
        generated = compiled.split("fn canonical_binding_result(", 1)[1].split("\n}", 1)[0]
        self.assertIn("return Ok(Some([", generated)
        self.assertIn("rbel_copy_expansion_spine(", generated)
        self.assertIn("fn rbel_expand_canonical_macro(", compiled)

        original = compile_bel.read_optimizer_helper
        for target, old, new in [
            ("rbel/expand-canonical-macro", "'fn", "'changed"),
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


class BoundedCharacterTests(unittest.TestCase):
    def test_only_exact_pure_recursive_calls_can_share_proofs(self):
        def lower(source, params=("items", "rest")):
            form = parse(iter(tokens(source)))
            return "\n".join(compile_bel.Lower("walk", params).render(form))
        source = "(if (no items) t (and rest (pair items) (char (car items))) (walk (cdr items) (cdr rest)))"
        output = lower(source)
        self.assertIn("TextChecks::inspect(", output)
        self.assertIn("cdr(&v_1)?", output)
        for changed in [source.replace("(cdr rest)", "rest"),
                        source.replace("(car items)", "(car rest)"),
                        source.replace(" t ", " rest "),
                        source.replace("(char ", "(atom ")]:
            self.assertNotIn("TextChecks::inspect(", lower(changed))
        token = compile_bel.inspection_enabled.set(False)
        try:
            self.assertNotIn("TextChecks::inspect(", lower(source))
        finally:
            compile_bel.inspection_enabled.reset(token)

    def test_canonical_helper_required_for_reusing_character_checks(self):
        definitions = list(compile_bel.read_defs())
        for name in ("pair", "no", "char"):
            altered = [(key, params, "nil" if key == name else body) for key, params, body in definitions]
            with patch.object(compile_bel, "read_defs", return_value=iter(altered)):
                self.assertNotIn("TextChecks::inspect(", compile_bel.render())
        self.assertIn("TextChecks::inspect(", compile_bel.render())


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


class IdentityRowTests(unittest.TestCase):
    def test_share_one_link_per_identity_test_and_advance(self):
        for name, key, rows in (("select", "item", "table"), ("scan", "what", "input")):
            for empty in (f"(id {rows} nil)", f"(no {rows})"):
                source = (f"(if {empty} nil (id {key} (car (car {rows}))) "
                          f"(car {rows}) ({name} {key} (cdr {rows})))")
                form = parse(iter(tokens(source)))
                result = "\n".join(compile_bel.Lower(name, [key, rows]).render(form))
                self.assertEqual(result.count("if identical_head(&args[0], &fields.0)?"), 4)
                self.assertEqual(result.count("let fields = link.borrow();"), 4)
                self.assertNotIn("identical_nested_head(", result)
        generated = compile_bel.render()
        caller = generated.split("fn bootstrap_global_cell(", 1)[1].split("\n}", 1)[0]
        self.assertIn("if identical_head(&args[0], &fields.0)?", caller)

    def test_decline_changed_branch_lookup_cursor_and_shadowed_operators(self):
        source = "(if (id xs nil) nil (id k (car (car xs))) (car xs) (scan k (cdr xs)))"
        def eligible(text, params=("k", "xs")):
            lower = compile_bel.Lower("scan", params)
            lower.predicate = lower.destructured = False
            return lower.identity_rows(parse(iter(tokens(text))))
        self.assertTrue(eligible(source))
        for changed in (source.replace("(id xs nil)", "(id k nil)"),
                        source.replace(" nil (id k", " xs (id k"),
                        source.replace("(id k", "(id (car k)"),
                        source.replace("(car (car xs))", "(car xs)"),
                        source.replace("(car xs) (scan", "(cdr xs) (scan"),
                        source.replace("(scan k", "(scan (xar k nil)"),
                        source.replace("(cdr xs)", "(car xs)"),
                        source.replace("(scan k", "(other k")):
            self.assertFalse(eligible(changed))
        for shadow in ("if", "id", "car", "cdr", "no", "nil", "scan"):
            self.assertFalse(eligible(source.replace(" k ", f" {shadow} "), (shadow, "xs")))
        self.assertFalse(eligible(source, ("k", "xs", "k")))
        token = compile_bel.inspection_enabled.set(False)
        try:
            self.assertFalse(eligible(source))
        finally:
            compile_bel.inspection_enabled.reset(token)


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


class IdentitySuffixTests(unittest.TestCase):
    def test_identity_suffix_must_project_exact_checked_source(self):
        definitions = list(compile_bel.read_defs())
        reads = compile_bel.identity_suffix_reads
        self.assertEqual(reads(definitions)["rbel/region-id-suffix"], "Head")
        self.assertEqual(reads(definitions)["rbel/region-character-suffix"], "RowHead")
        self.assertRegex(compile_bel.render(), r'\("rbel/region-character-suffix", [0-9]+, SuffixRead::RowHead\)')
        additions = [
            ("pick", ["k", "xs"], parse(iter(tokens(
                "(if (or (no xs) (id k (car (car xs)))) (list xs) (pick k (cdr xs)))")))),
            ("probe", ["item", "rows"], parse(iter(tokens("(if (char item) (pick item rows))")))),
        ]
        self.assertEqual(reads(definitions + additions)["probe"], "RowHead")
        for target, old, new in [
            ("pick", "id", "="), ("pick", "or", "and"), ("pick", "list", "changed"),
            ("pick", "cdr", "car"), ("probe", "char", "pair"), ("probe", "rows", "item"),
            ("char", "type", "car"), ("no", "nil", "t"),
        ]:
            current = [(name, params, compile_bel.replace_form(body, old, new) if name == target else body)
                       for name, params, body in definitions + additions]
            with self.subTest(target=target, old=old):
                self.assertNotIn("probe", reads(current))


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


class QueryLinkTests(unittest.TestCase):
    def test_require_all_capture_and_return_edges(self):
        links = compile_bel.query_links
        self.assertTrue(links("Some((scan, equality))"))
        self.assertFalse(links("None"))
        original = compile_bel.read_active_reference
        for target, old, new in (
            ("in", "ys", "x"),
            ("mem", "=", "id"),
            ("get", "car", "cdr"),
            ("find", "match", "xs"),
        ):
            def source(name):
                params, body = original(name)
                if name == target:
                    body = compile_bel.replace_form(body, old, new)
                return params, body

            with self.subTest(name=target), patch.object(compile_bel, "read_active_reference", side_effect=source):
                self.assertFalse(links("Some((scan, equality))"))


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
