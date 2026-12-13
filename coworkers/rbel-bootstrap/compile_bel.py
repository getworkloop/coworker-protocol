"""Compile audited bundled Bel closures during the startup image build.

The emitter lowers a small first-order subset and leaves other routines in
the VM. The runtime verifies the closure syntax and keeps live fallback calls.
"""
import hashlib
import json
import re
import sys
from contextvars import ContextVar
from itertools import chain
from pathlib import Path

root = Path(__file__).resolve().parents[2]
DISPATCH_SOURCE_SHA256 = "6dc26a1e6f709655ffddfdb264ba046991dd43fe5629fef5d813fab6b35c545f"


def canonical_dispatch_source():
    try:
        return hashlib.sha256((root / "areas/rbel/bootstrap-dispatch.bel").read_bytes()).hexdigest() == DISPATCH_SOURCE_SHA256
    except OSError:
        return False


paths = ("areas/rbel/repl.rbel.md", "areas/rbel/repl-reader.rbel.md", "areas/rbel/bel.rbel.md", "areas/rbel/rbel.rbel.md")
bootstrap_compiled = frozenset("""
no atom cadr bootstrap-parameter-list-p
host-expand-pattern-fn bootstrap-expand-fn bootstrap-expand-if bootstrap-expand-let
proper pair char string literal bootstrap-global-cell inwhere get variable ev mev binding lookup append evmark
rbel/number-ratio-shape rbel/number-shape rbel/plain-symbol-tail rbel/quoted-chars rbel/tree-seen rbel/tree-string rbel/display-tree-items rbel/display-tree-item
rbel/printable-count rbel/decimal-digit rbel/decimal-count-text rbel/zero-imaginary rbel/decimal-ratio-text rbel/real-number-text
rbel/decimal-digit-value rbel/decimal-reader-ratio rbel/decimal-reader-word
rbel/unary-copy-onto rbel/unary-less rbel/sample-unary-bits rbel/compiled-sample-below
rbel/word-special rbel/finish-token rbel/token-whitespace rbel/tokenize-characters rbel/tokens-default
rbel/region-id-suffix rbel/region-row-suffix rbel/region-character-rows rbel/region-character-suffix
rbel/character-member rbel/simple-reader-text rbel/finite-spine rbel/equal-to-text rbel/gets-text-entry
rbel/short-key-text rbel/short-key-rows rbel/plain-key rbel/first-key-entry rbel/opaque-binary-call
rbel/read-alphabetic-word rbel/read-ordinary-atom rbel/alphabetic-character
rbel/dedup-characters rbel/dedup-default
rbel/repl-reverse-onto repl-reverse rbel/repl-skip-space rbel/repl-space
rbel/repl-break-character rbel/repl-break rbel/repl-word-span rbel/repl-consumed-text
rbel/reader-ok rbel/reader-error rbel/reader-skip-comment rbel/reader-skip rbel/reader-word
rbel/reader-more rbel/reader-done rbel/reader-accept rbel/reader-open rbel/reader-in-list rbel/reader-dispatch
rbel/reader-step rbel/reader-iterate rbel/reader-form
rbel/sort-length-count rbel/sort-key rbel/sort-insert-key rbel/sort-values rbel/sort-keyed rbel/sort-known-keys
rbel/countdown-start rbel/countdown-step rbel/countdown-equal
rbel/unary-cut rbel/unary-product rbel/unary-divmod rbel/unary-gcd rbel/canonical-count rbel/normalized-real
rbel/checked-real-part rbel/floor-real rbel/mod-real rbel/compiled-real-add rbel/compiled-real-divide rbel/compiled-real-operation rbel/compiled-real-order
""".split())
fence_helpers = frozenset("""
rbel/fence-descriptor rbel/fence-append-binding rbel/fence-prefix rbel/fence-word-is rbel/fence-language-p rbel/fence-directives
rbel/fence-opening rbel/fence-line rbel/fence-only-ticks
""".split())
compiled = bootstrap_compiled | fence_helpers | frozenset("""
rbel/repl-line rbel/repl-split-lines rbel/repl-plain-run rbel/repl-text-word rbel/repl-words
repl-fold rbel/repl-run-example rbel/repl-run-section rbel/repl-finish-example rbel/repl-example-result rbel/repl-render-loaded
rbel/repl-validate rbel/repl-validate-sections rbel/constant-result
rbel/repl-lines rbel/repl-section rbel/repl-fence-kind rbel/repl-fence-binding rbel/repl-buffered-p rbel/repl-block-buffer rbel/repl-buffer-block rbel/repl-scan
rbel/repl-flatten rbel/repl-prepend-text
rbel/repl-reverse-onto repl-reverse rbel/repl-skip-space rbel/repl-space
rbel/repl-break-character rbel/repl-break rbel/repl-word-span rbel/repl-consumed-text
rbel/repl-expectation-marker rbel/repl-read-example rbel/repl-read-forms rbel/repl-read
rbel/reader-ok rbel/reader-error rbel/reader-skip-comment rbel/reader-skip rbel/reader-word
rbel/reader-more rbel/reader-done rbel/reader-accept rbel/reader-open rbel/reader-in-list rbel/reader-dispatch
rbel/reader-step rbel/reader-iterate rbel/reader-form
""".split())
# Bound recursive expansion so the generated plan stays within the VM depth margin.
bounded_rest = {"bootstrap-expand-if": 12, "bootstrap-expand-and": 12, "bootstrap-expand-or": 12}
ordinary_macro_sources = {
    "and": ("bootstrap-control.bel", "bootstrap-expand-and", "canonical_private_if_and_quote"),
    "or": ("bootstrap-control.bel", "bootstrap-expand-or", "canonical_private_if_and_quote"),
}
symbol_tree_scans = frozenset({"host-pattern-contains"})
# Pass these fixed parser results directly into their destructuring callers.
reader_results = {"rbel/read-ordinary-atom": 3, "rbel/repl-read-example": 3}
destructured_results = {**reader_results, "rbel/reader-form": 3}
predicate_helpers = frozenset({
    "rbel/repl-space", "rbel/repl-break", "rbel/repl-break-character", "rbel/alphabetic-character",
})
# These reference closures are inlined by the pure atomic and list rules.
guarded_helpers = frozenset("""
rbel/region-dispatch = all some in mem caris begins list cons reduce find map keep caddr cddr
""".split())
static_predicates = {("all", "char"): "all-with-char"}
# These audited unary tests use only live reads. Generate a second entry
# returning bool so tests need neither owned arguments nor intermediate
# Bel results. The public entries still produce their actual values.
borrowed_tests = frozenset({"atom", "pair", "char", "proper", "string", "literal", "variable",
                            *static_predicates.values()})
# All lowerers in a render, including optimizer helpers, share this decision.
inspection_enabled = ContextVar("inspection_enabled", default=True)
tail_regions = {
    "rbel/region-dispatch": {"err", "apply"},
    "ev": {"mev", "vref", "sigerr", "evcall"},
    "mev": {"ev", "sched"},
    "evmark": {"mev", "sigerr"},
    "bootstrap-expand-or": {"bootstrap-or-form"},
}
region_globals = {"err", "rbel/number-shape", "rbel/compiled-find", "rbel/compiled-map", "rbel/integer/native-equal", "rbel/integer/contains-candidate", "vmark", "forms", "id", "=", "bootstrap-primitives", "i1", "srzero", "rbel/printer-globe", "rbel/sample-known-whole", "rbel/repeat-compiled-body", "rbel/sort-known-keys", "rbel/read-compiled-text", "rbel/compiled-real-operation", "rbel/compiled-real-order", "rbel/repl-code-form", "rbel/repl-run-example", "rbel/repl-prepend-text"}
optimizer_helpers = {"bootstrap-reduce-join", "bootstrap-stack-binding", "bootstrap-reverse-onto", "bootstrap-append-prefixes", "rbel/repl-next-fence", "rbel/repl-split-cursors"}
region_globals.update({"rbel/countdown-start", "rbel/countdown-step", "rbel/countdown-equal"})
region_helpers = frozenset("""
public-region-countdown public-region-countdown-bridge public-region-countdown-operand
public-region-countdown-form public-region-countdown-forms
public-region-root public-region-callees public-region-binding-prefix public-region-subject public-region-residual public-region-compact-bind public-region-proper-parameters public-region-shadowed public-region-operator public-region-contains public-region-fresh public-region-names public-region-pattern public-region-symbol public-region-bind public-region-function public-region-leading-check public-region-fixed-pattern public-region-owned-function public-region-logical public-region-entry public-region-callback public-region-arguments public-region-application public-region-form""".split())
public_helpers = frozenset("""
public-plan-cell public-plan-quote public-plan-member public-plan-parameters public-plan-string
public-plan-arguments public-plan-closure public-plan-operator public-plan-if
public-plan-application public-plan-form public-plan-library-specs public-plan-same-syntax
public-plan-library-functions public-plan-library-primitives
public-plan-get-arguments public-plan-library-call
public-plan-current-library-binding public-plan-unary public-plan-known-whole
public-plan-repeat-random public-plan-repeat public-plan-do-with-literal-tail public-plan-root
public-plan-first-true public-plan-apply-or public-plan-let public-plan-new-list
public-plan-local-spine public-plan-local-location public-plan-fresh-let-body
public-plan-pattern-names public-plan-host-pattern-scope public-plan-pattern-let
public-plan-quoted-atom public-plan-atomic-equality public-plan-bind-locals public-plan-callback public-plan-find
public-plan-named-callback public-plan-map
public-plan-pcase-test public-plan-pcase-branches public-plan-pcase
public-plan-whole-value public-plan-sort-order public-plan-sort-mode public-plan-proper-list public-plan-sort-input public-plan-sort
public-plan-read-queue
public-plan-public-form public-plan-form-entry public-plan-builtin-form
public-plan-exit-value public-plan-continuation-exit
public-plan-immediate-catch public-plan-ccc-body public-plan-immediate-ccc
public-plan-real-value public-plan-real-operand public-plan-real-arithmetic
""".split())
fallback = frozenset("""rbel/integer/contains-candidate rbel/tree-token rbel/plain-symbol-name sym nom host-pattern-bind coin rbel/reader-escaped-symbol rbel/reader-target rbel/reader-shared rbel/reader-word-value rbel/reader-close rbel/reader-deliver rbel/reader-character rbel/reader-string
rbel/repl-rejoin-output rbel/repl-output-begin rbel/repl-output-end rbel/repl-output-lines rbel/repl-example-result-with-output
rbel/repl-render rbel/evaluate-form repl-fold rbel/repl-finish-example rbel/repl-saved-result""".split())
fallback = fallback | frozenset("""rbel/repl-run-example-with-output
rbel/repl-run-section-with-output rbel/repl-finish-example-with-output""".split())
named_chars = {r"\lf": r"\n", r"\tab": r"\t", r"\cr": r"\r", r"\bel": r"\x07", r"\sp": " "}

def tokens(source):
    i = 0
    while i < len(source):
        c = source[i]
        if c.isspace():
            i += 1
        elif c == ";":
            j = source.find("\n", i)
            i = len(source) if j < 0 else j
        elif c == chr(92) and i + 1 < len(source) and not source[i+1].isalpha():
            yield source[i:i+2]
            i += 2
        elif c in "()":
            yield c
            i += 1
        elif c == '"':
            j = i + 1
            while source[j] != '"':
                j += 2 if source[j] == chr(92) else 1
            yield source[i:j+1]
            i = j + 1
        else:
            j = i + 1
            while j < len(source) and not source[j].isspace() and source[j] not in "();":
                j += 1
            yield source[i:j]
            i = j

def parse(items):
    tok = next(items)
    if tok != "(":
        assert tok != ")"
        return tok
    children = []
    while (tok := next(items)) != ")":
        children.append(parse(chain([tok], items)) if tok == "(" else tok)
    return children

def read_active_reference(name):
    if name == "rbel/region-dispatch":
        source = (root / "areas/rbel/bootstrap-library.bel").read_text()
        _, _, params, body = parse(iter(tokens(source[source.index("(def " + name + " "): ])))
        return params, body
    overrides = (root / "areas/rbel/bootstrap-reference-overrides.bel").read_text()
    signature = r"(?m)^\(def " + re.escape(name) + r"(?=\s)"
    if match := re.search(signature, overrides):
        op, symbol, params, body = parse(iter(tokens(overrides[match.start():])))
        assert op == "def" and symbol == name
        return params, body
    source = (root / "areas/rbel/bel.rbel.md").read_text()
    fence = r"^```"
    tag = "" if name == "+" else " (?:bootstrap|runtime)"
    blocks = re.findall(fence + "rbel code" + tag + r"\n(.*?)" + fence + "$",
                       source, re.M | re.S)
    signature = r"(?m)^\(def " + re.escape(name) + r"(?=\s)"
    matches = [block[match.start():] for block in blocks if (match := re.search(signature, block))]
    assert len(matches) == 1, name
    op, symbol, params, body = parse(iter(tokens(matches[0])))
    assert op == "def" and symbol == name
    return params, body


def bind_predicate(form, function, parameter, predicate, specialized):
    if not isinstance(form, list):
        assert form != parameter
        return form
    operator, *arguments = form
    if operator == function:
        assert arguments and arguments[0] == parameter
        operator, arguments = specialized, arguments[1:]
    elif operator == parameter:
        operator = predicate
    return [operator, *(bind_predicate(arg, function, parameter, predicate, specialized)
                        for arg in arguments)]


def read_defs():
    sources = [(root / file).read_text() for file in paths if file != "areas/rbel/bel.rbel.md"]
    sources.append((root / "areas/rbel/bootstrap-sampling.bel").read_text())
    sources.append((root / "areas/rbel/bootstrap-library.bel").read_text())
    sources.append((root / "areas/rbel/bootstrap-words.bel").read_text())
    sources.append((root / "areas/rbel/bootstrap-sort.bel").read_text())
    sources.append((root / "areas/rbel/bootstrap-arithmetic.bel").read_text())
    sources.append((root / "areas/rbel/bootstrap-assignment.bel").read_text())
    sources.append((root / "areas/rbel/bootstrap-patterns.bel").read_text())
    core = (root / "areas/rbel/bootstrap-core.bel").read_text()
    fences = (root / "areas/rbel/bootstrap-fences.bel").read_text()
    for name in sorted(compiled | symbol_tree_scans | {"rbel/evaluate-form"}):
        if name in fence_helpers:
            marker = f"(set {name}\n"
            op, actual, function = parse(iter(tokens(fences[fences.index(marker):])))
            assert (op, actual, function[0]) == ("set", name, "fn")
            yield name, function[1], function[2]
            continue
        marker = "(rbel-bind (cdr (lit . " + name + "))"
        if marker in core:
            _, binder, (closure, params, body) = parse(iter(tokens(core[core.index(marker):])))
            assert binder == ["cdr", ["lit", ".", name]] and closure == "rbel-closure"
            yield name, params, body
            continue
        marker = "(rbel-bind '" + name
        if (match := re.search(re.escape(marker) + r"(?=\s)", core)):
            _, binder, (closure, params, body) = parse(iter(tokens(core[match.start():])))
            assert binder == "'" + name and closure == "fn"
            yield name, params, body
            continue
        assignment = r"(?m)^\(set " + re.escape(name) + r"\s+(\(fn\s)"
        if (match := re.search(assignment, core)):
            _, params, body = parse(iter(tokens(core[match.start(1):])))
            yield name, params, body
            continue
        matches = [s[match.start():] for s in sources if (match := re.search(r"(?m)^\(def " + re.escape(name) + r"(?=\s)", s))]
        if not matches:
            if name in symbol_tree_scans:
                continue
            params, body = read_active_reference(name)
            yield name, params, body
            continue
        assert len(matches) == 1, name
        definition, actual, params, body = parse(iter(tokens(matches[0])))
        assert definition == "def" and actual == name
        yield name, params, body

def lower_if(clauses):
    if len(clauses) <= 1:
        return clauses[0] if clauses else "nil"
    return ["rbel-branch", clauses[0], clauses[1], lower_if(clauses[2:])]

def call_name(op):
    return op.replace("/", "_").replace("-", "_")

symbol_indices = {}
literal_count = 0

def syntax(form):
    if isinstance(form, list):
        return "(" + " ".join(map(syntax, form)) + ")"
    return form

def string_paths(form, path=""):
    if isinstance(form, list):
        for index, child in enumerate(form):
            yield from string_paths(child, path + "d" * index + "a")
    elif form.startswith('"'):
        yield id(form), path

def constant(name):
    return f"constant({symbol_indices.setdefault(name, len(symbol_indices))})"

def includes(form, value):
    return any(includes(arg, value) for arg in form) if isinstance(form, list) else form == value

def replace_form(form, old, new):
    if form == old:
        return new
    return [replace_form(arg, old, new) for arg in form] if isinstance(form, list) else form

def is_character(form):
    return isinstance(form, str) and (form in named_chars or
                                     (form.startswith(chr(92)) and len(form) == 2))


def known_atom(form):
    if isinstance(form, list):
        return len(form) == 2 and form[0] == "type"
    return (form in ("nil", "t", "o") or (form.startswith("'") and len(form) > 1)
            or is_character(form))


def identity_suffix_reads(definitions):
    # A complete miss in either scan returns a singleton containing nil.
    # Only the verified character domain can enter either callback.
    # Keep the predicate argument and tail update in the same slots.
    resolved = {name: (params, body) for name, params, body in definitions}
    if not inspection_enabled.get() or resolved.get("no") != (["x"], ["id", "x", "nil"]):
        return {}
    reserved = {"if", "or", "no", "id", "car", "cdr", "list", "char", "nil", "t"}
    scans = {}
    candidates = []
    for name, (params, body) in resolved.items():
        if (not isinstance(params, list) or len(params) != 2 or not all(isinstance(x, str) for x in params)
                or len(set(params)) != 2 or (reserved | {name}).intersection(params)):
            continue
        key, items = params
        for path, item in [("Head", ["car", items]), ("RowHead", ["car", ["car", items]])]:
            if body == ["if", ["or", ["no", items], ["id", key, item]],
                        ["list", items], [name, key, ["cdr", items]]]:
                scans[name] = path
        if (isinstance(body, list) and len(body) == 3 and body[:2] == ["if", ["char", key]]
                and isinstance(body[2], list) and body[2][1:] == [key, items]
                and isinstance(body[2][0], str) and body[2][0] not in params):
            candidates.append((name, body[2][0]))
    if resolved.get("char") == (["x"], ["=", ["type", "x"], "'char"]):
        for name, target in candidates:
            if target in scans:
                scans[name] = scans[target]
    return scans


def unary_read(params, body):
    """A bounded tree of primitive reads with exactly one lexical input."""
    if not isinstance(params, list) or len(params) != 1 or not isinstance(params[0], str):
        return False
    param = params[0]
    if param in (".", "nil", "t", "o", "car", "cdr", "type", "id") or not isinstance(body, list):
        return False

    def read(node, fuel):
        if isinstance(node, str):
            return node in ("nil", param)
        if not fuel or not isinstance(node, list) or not node:
            return False
        op, *inputs = node
        if op in ("car", "cdr", "type"):
            return len(inputs) == 1 and read(inputs[0], fuel - 1)
        return op == "id" and len(inputs) == 2 and all(read(x, fuel - 1) for x in inputs)

    return read(body, 4)


class Lower:
    def __init__(self, name, params, internal_errors=False, closure_tail=False, handoff=False):
        self.handoff = handoff
        self.internal_errors = internal_errors
        self.closure_tail = closure_tail
        self.name = name
        self.rest = params if name in bounded_rest else None
        if self.rest is not None:
            assert isinstance(params, str) and params != "nil"
            params = [params]
        self.params = {arg: f"v_{i}" for i, arg in enumerate(params)}
        self.index = len(self.params)
        self.literals = {}
        self.paths = {}
        self.read_only = False
        self.borrow_inspection = inspection_enabled.get()
        self.borrow_fields = self.borrow_inspection and name in ("ev", "mev")

    def slot(self):
        result = f"v_{self.index}"
        self.index += 1
        return result

    def borrow(self, form, slots):
        return "&" + slots[form] if isinstance(form, str) and form in slots else "&(" + self.expr(form, slots) + ")"

    def expr(self, form, slots):
        if isinstance(form, str):
            if form in slots:
                return slots[form] + ".clone()"
            if form in region_globals:
                return f'evaluator.globals.get({json.dumps(form)}).ok_or({json.dumps("unbound symbol: "+form)})?.clone()'
            if form == "nil":
                return "Value::Nil"
            if form in ("t", "o"):
                return constant(form)
            if form[0] == "'":
                return constant(form[1:])
            if form[0] == '"':
                global literal_count
                key = id(form)
                if key not in self.literals:
                    self.literals[key] = literal_count
                    literal_count += 1
                return f"evaluator.compiled_literals[{self.literals[key]}].clone()"
            if form in named_chars:
                return f"Value::Character('{named_chars[form]}')"
            if form.startswith(chr(92)) and len(form) == 2:
                char = form[1].replace(chr(92), chr(92)*2).replace("'", chr(92)+"'")
                return f"Value::Character('{char}')"
            raise ValueError(form)

        op, *args = form
        sub = lambda item: self.expr(item, slots)
        ref = lambda item: self.borrow(item, slots)
        cond = lambda item: self.test(item, slots)
        if isinstance(op, list) and op[0] == "fn":
            _, parameters, body = op
            assert len(parameters) == len(args) == len(set(parameters))
            assert all(isinstance(name, str) and name != "." for name in parameters)
            bindings = {name: self.slot() for name in parameters}
            declarations = " ".join(f"let {slot} = {sub(arg)};" for slot, arg in zip(bindings.values(), args))
            return f"{{ {declarations} {self.expr(body, {**slots, **bindings})} }}"
        if op == "let":
            name, bound, body = args
            assert isinstance(name, str)
            slot = self.slot()
            return f"{{ let {slot} = {sub(bound)}; {self.expr(body, {**slots, name: slot})} }}"
        if op == "if":
            return sub(lower_if(args))
        if op in ("and", "or"):
            if not args:
                return sub("t" if op == "and" else "nil")
            if len(args) == 1:
                return sub(args[0])
            first = self.slot()
            value, rest = sub(args[0]), sub([op, *args[1:]])
            nil_case, other = (f"{first}", rest) if op == "and" else (rest, first)
            return f"{{ let {first} = {value}; if matches!({first}, Value::Nil) {{ {nil_case} }} else {{ {other} }} }}"
        if op == "rbel-branch":
            test, yes, no = args
            return f"if {cond(test)} {{ {sub(yes)} }} else {{ {sub(no)} }}"
        if op == "cdr" and isinstance(args[0], list) and args[0][:2] == ["lit", "."]:
            return constant(args[0][2])
        if op == "type":
            return f"type_value(evaluator, {sub(args[0])})?"
        if op == "err":
            # Planner budget aborts are internal control flow, not user errors.
            # Never enter the Bel printer while declining speculative work.
            if self.internal_errors and len(args) == 1 and isinstance(args[0], str) and args[0].startswith("'"):
                # Keep unrelated generated constant indices unchanged.
                sub(args[0])
                return f"Err::<Value, String>({json.dumps(args[0][1:])}.into())?"
            return f"{{ let error = {sub(args[0])}; Err::<Value, String>(evaluator.error_text(error))? }}"
        if op in ("car", "cdr"):
            return f"{op}({ref(args[0])})?"
        if op == "cadr":
            return f"car(&cdr({ref(args[0])})?)?"
        if op == "cddr":
            return f"cdr(&cdr({ref(args[0])})?)?"
        if op == "get" and op not in slots and len(args) == 3 and args[2] == "id" and "id" not in slots:
            values = ", ".join(map(sub, args[:2]))
            return f"bootstrap_global_cell(evaluator, &[{values}])?"
        if op == "join" or (op == "cons" and len(args) == 2 and op not in slots):
            return f"Value::pair({', '.join(map(sub, args))})"
        if op == "rbel-host-call" and self.rest is not None:
            fn, remaining = args
            assert fn == self.name
            tail = remaining
            while isinstance(tail, list) and len(tail) == 2 and tail[0] == "cdr":
                tail = tail[1]
            assert tail == self.rest and remaining != self.rest
            return f"{call_name(self.name)}_rest(evaluator, {sub(remaining)})?"
        if op == "list":
            return f"list([{', '.join(map(sub, args))}])"
        if op == "rbel/repl-host" and args[0] == "'space":
            return f"space({ref(args[1])})"
        if op == "rbel/repl-host":
            if args[0] not in {
                "'symbol", "'located", "'reader-budget", "'loaded-output",
                "'binding-name", "'bind-block",
                "'profile-check-start", "'profile-check-end",
            }:
                raise ValueError(f"unsupported host operation {args[0]}")
            values = ", ".join(map(sub, args))
            arguments = self.slot()
            return f"{{ let {arguments} = [{values}]; host(evaluator, &{arguments})? }}"
        if (op in compiled or op in optimizer_helpers or op in public_helpers or op in region_helpers or op == "rbel/repl-word-span-symbol") and op not in fallback and op not in slots and op not in tail_regions:
            vals = ", ".join(map(sub, args))
            values = self.slot()
            return f"{{ let {values} = [{vals}]; {call_name(op)}(evaluator, &{values})? }}"
        if self.name == "rbel/repl-run-example" and op in ("rbel/evaluate-form", "rbel/repl-finish-example"):
            values = ", ".join(map(sub, args))
            argv = self.slot()
            if op == "rbel/evaluate-form":
                return (f"{{ let {argv} = [{values}]; let constant = rbel_constant_result(evaluator, &{argv})?; "
                        f'if matches!(constant, Value::Nil) {{ evaluator.runtime_call("{op}", Vec::from({argv}))? }} '
                        f"else {{ constant }} }}")
            return (f"{{ let {argv} = [{values}]; if evaluator.compiler_dependencies() == initial_dependencies {{ "
                    f"{call_name(op)}(evaluator, &{argv})? }} else {{ "
                    f'evaluator.runtime_call("{op}", Vec::from({argv}))? }} }}')
        if op in fallback and op not in slots:
            vals = ", ".join(map(sub, args))
            values = self.slot()
            return f"{{ let {values} = vec![{vals}]; evaluator.runtime_call(\"{op}\", {values})? }}"
        # A comparison against an atom takes the audited identity arm of =.
        if op == "=" and op not in slots and len(args) == 2 and any(map(known_atom, args)):
            return f"truth(identical({ref(args[0])}, {ref(args[1])}))"
        if op == "in" and op not in slots and args and all(map(known_atom, args[1:])):
            item, candidates = self.slot(), self.slot()
            opts = ", ".join(map(sub, args[1:]))
            return (f"{{ let {item} = {sub(args[0])}; let {candidates}: [Value; {len(args) - 1}] = [{opts}]; "
                    f"match {candidates}.iter().position(|candidate| identical(&{item}, candidate)) {{ "
                    f"Some(index) => list({candidates}[index..].iter().cloned()), None => Value::Nil }} }}")
        if op == "caris" and op not in slots and len(args) == 2 and known_atom(args[1]):
            item, head = self.slot(), self.slot()
            return (f"{{ let {item} = {sub(args[0])}; let {head} = {sub(args[1])}; "
                    f"if matches!(atom(evaluator, &[{item}.clone()])?, Value::Nil) {{ "
                    f"truth(identical(&car(&{item})?, &{head})) }} else {{ Value::Nil }} }}")
        if op not in slots and args and isinstance(args[0], str) and args[0] not in slots:
            specialized = static_predicates.get((op, args[0]))
            if specialized:
                values = ", ".join(map(sub, args[1:]))
                return f"{call_name(specialized)}(evaluator, &[{values}])?"
        if op in ("no", "id"):
            return f"if {cond(form)} {{ {constant('t')} }} else {{ Value::Nil }}"
        raise ValueError((op, form))

    def test(self, form, slots):
        if isinstance(form,list):
            op, *args = form
            if op in ("and", "or"):
                return "(" + (" && " if op=="and" else " || ").join(self.test(arg,slots) for arg in args) + ")"
            if op == "no":
                return f"!({self.test(args[0], slots)})"
            if (self.borrow_inspection and isinstance(op, str) and op not in slots and len(args) == 1 and op in borrowed_tests
                and (self.read_only or (isinstance(args[0], str) and args[0] in slots))):
                value = self.borrow(args[0], slots)
                return f"{call_name(op)}_predicate(evaluator, {value})?"
            if self.read_only:
                if op == "if":
                    return self.test(lower_if(args), slots)
                if op == "rbel-branch":
                    condition, yes, no = (self.test(arg, slots) for arg in args)
                    return f"(if {condition} {{ {yes} }} else {{ {no} }})"
                if op == "=" and op not in slots and len(args) == 2 and any(map(known_atom, args)):
                    return self.test(["id", *args], slots)
                if op == "in" and op not in slots and len(args) > 1:
                    subject, *choices = args
                    if (isinstance(subject, list) and len(subject) == 2 and subject[0] == "type"
                        and "type" not in slots and all(isinstance(x, str) and x.startswith("'") for x in choices)):
                        patterns = " | ".join(json.dumps(x[1:]) for x in choices)
                        return f"matches!(({self.borrow(subject[1], slots)}).type_name(), {patterns})"
                    if (isinstance(subject, str) and subject in slots
                        and all(isinstance(x, str) and x not in slots and
                                (x in ("nil", "t", "o") or x.startswith("'")) for x in choices)):
                        value = self.borrow(subject, slots)
                        tests = [f"matches!({value}, Value::Nil)" if x == "nil"
                                 else f"named({value}, {json.dumps(x if x in ('o', 't') else x[1:])})"
                                 for x in choices]
                        return "(" + " || ".join(tests) + ")"
                if (op == "caris" and op not in slots and len(args) == 2 and isinstance(args[0], str)
                    and args[0] in slots and isinstance(args[1], str) and args[1].startswith("'")):
                    value = self.borrow(args[0], slots)
                    # Closures and primitives also report pair, but car must fail on them.
                    name = json.dumps(args[1][1:])
                    return (f'(match {value} {{ Value::Pair(cell) => named(&cell.borrow().0, {name}), '
                            f'other => other.type_name() == "pair" && named(&car(other)?, {name}) }})')
                if isinstance(op, str) and op not in slots and len(args) == 2 and isinstance(args[0], str) and args[0] not in slots:
                    specialized = static_predicates.get((op, args[0]))
                    if specialized:
                        return f"{call_name(specialized)}_predicate(evaluator, {self.borrow(args[1], slots)})?"
            if op == "in" and op not in slots and len(args) > 1 and all(map(is_character, args[1:])):
                patterns = " | ".join(self.expr(arg, slots) for arg in args[1:])
                return f"matches!({self.borrow(args[0], slots)}, {patterns})"
            if isinstance(op, str) and op in predicate_helpers and op not in slots:
                values = ", ".join(self.expr(arg, slots) for arg in args)
                return f"{call_name(op)}_predicate(evaluator, &[{values}])?"
            if op == "rbel/repl-host" and args[0] == "'space":
                return f"super::super::super::document_repl::space({self.borrow(args[1], slots)})"
            if op == "rbel/repl-host" and args[0] == "'pair":
                return f"matches!({self.borrow(args[1], slots)}, Value::Pair(_))"
            if op == "id":
                a, b = args
                # Only borrow through already evaluated locals. Arbitrary
                # expressions must keep normal evaluation and error order.
                if (isinstance(a, str) and a in slots and not {"id", "car"}.intersection(slots)
                    and isinstance(b, list) and len(b) == 2 and b[0] == "car"
                    and isinstance(b[1], list) and len(b[1]) == 2 and b[1][0] == "car"
                    and isinstance(b[1][1], str) and b[1][1] in slots):
                    return f"identical_nested_head(&{slots[a]}, &{slots[b[1][1]]})?"
                if (isinstance(a, list) and len(a) == 2 and a[0] == "type"
                    and "type" not in slots and b in ("'pair", "'symbol", "'stream", "'char")):
                    return f"({self.borrow(a[1], slots)}).type_name() == {json.dumps(b[1:])}"
                if (not {"t", "nil", "if"}.intersection(slots)
                    and all(isinstance(term, list) and len(term) == 4 and term[0] == "if"
                            and term[2:] == ["t", "nil"] for term in args)):
                    return f"(({self.test(a[1], slots)}) == ({self.test(b[1], slots)}))"
                if is_character(b):
                    return f"matches!({self.borrow(a, slots)}, {self.expr(b, slots)})"
                if isinstance(b, str) and b.startswith("'"):
                    return f"matches!({self.borrow(a,slots)}, Value::Symbol(name) if name.as_ref() == {json.dumps(b[1:])})"
                return f"identical({self.borrow(a,slots)}, {self.borrow(b,slots)})"
        if isinstance(form, str) and form in ("t", "nil") and form not in slots:
            return str(form == "t").lower()
        return f"!matches!({self.borrow(form,slots)}, Value::Nil)"

    def borrowed_fields(self, arguments, slots, indent):
        # The audited tail regions only inspect their inputs and construct
        # a Step. Never keep a Ref across a call back into Bel. Share common
        # prefixes while evaluating projections in the original order.
        out = ["    " * indent + "let empty = (Value::Nil, Value::Nil);"]
        seen = {}
        def project(arg):
            if isinstance(arg, str):
                return slots[arg]
            op, parent = arg
            assert op in ("car", "cdr", "cadr") and op not in slots
            if op == "cadr":
                return project(["car", ["cdr", parent]])
            value = project(parent)
            if value not in seen:
                slot = seen[value] = self.slot()
                out.extend("    " * indent + line for line in [
                    f"let {slot} = match &{value} {{",
                    "    Value::Pair(pair) => Some(pair.borrow()),",
                    "    Value::Nil => None,",
                    '    _ => return Err("expected a pair".into()),',
                    "};",
                    f"let {slot} = {slot}.as_deref().unwrap_or(&empty);",
                ])
            return seen[value] + (".0" if op == "car" else ".1")
        fields = [project(arg) for arg in arguments]
        return out, fields

    def emit(self, form, slots, indent):
        line = lambda txt: "    " * indent + txt
        def return_value(value):
            if self.name in tail_regions:
                value = f"Some(Step::Done({value}))"
            return line(f"return Ok({value});")

        if isinstance(form, list) and form[0] == "if":
            form = lower_if(form[1:])
        if isinstance(form, list) and form[0] == "let":
            _, name, expression, body = form
            slot = self.slot()
            return [line(f"let {slot} = {self.expr(expression, slots)};"),
                    *self.emit(body, {**slots, name: slot}, indent)]
        if isinstance(form, list) and form[0] == "rbel/repl-let":
            _, names, value, body = form
            if isinstance(value, list) and value and isinstance(value[0], str) and value[0] not in slots:
                count = destructured_results.get(value[0])
                if count == len(names):
                    arguments = ", ".join(self.expr(arg, slots) for arg in value[1:])
                    values = self.slot()
                    fields = [self.slot() for _ in names]
                    empty = ", ".join(["Value::Nil"] * count)
                    return [
                        line(f"let {values} = [{arguments}];"),
                        line(f"let [{', '.join(fields)}] = {call_name(value[0])}_result(evaluator, &{values})?.unwrap_or([{empty}]);"),
                        *self.emit(body, {**slots, **dict(zip(names, fields))}, indent),
                    ]
            cursor = self.slot()
            expression = self.expr(value, slots)
            if len(names) == 2 and isinstance(value, list) and value[0] == "rbel/repl-word-span":
                converted = ["rbel/repl-host", "'symbol", names[0]]
                changed = replace_form(body, converted, "compiler-symbol-slot")
                if changed != body and not includes(changed, names[0]):
                    body = replace_form(changed, "compiler-symbol-slot", names[0])
                    rewritten = ["rbel/repl-word-span-symbol", *value[1:]]
                    expression = self.expr(rewritten, slots)
            out = [line(f"let {cursor} = {expression};")]
            nested = slots.copy()
            for index, name in enumerate(names):
                slot = self.slot()
                nested[name] = slot
                out.append(line(f"let {slot} = car(&{cursor})?;"))
                if index+1 < len(names):
                    rest = self.slot()
                    out.append(line(f"let {rest} = cdr(&{cursor})?;"))
                    cursor = rest
            return out + self.emit(body, nested, indent)
        if isinstance(form, list) and form[0] == "rbel-branch":
            _, condition, yes, no = form
            return [line("if " + self.test(condition, slots) + " {"),
                    *self.emit(yes, slots, indent+1), line("} else {"),
                    *self.emit(no, slots, indent+1), line("}")]
        if isinstance(form, list) and form[0] in ("and", "or"):
            op, *operands = form
            if not operands:
                return self.emit("t" if op == "and" else "nil", slots, indent)
            out = []
            for operand in operands[:-1]:
                if op == "and":
                    out.extend([line(f"if !({self.test(operand, slots)}) {{"),
                                "    " + return_value("Value::Nil"), line("}")])
                else:
                    slot = self.slot()
                    out.extend([line(f"let {slot} = {self.expr(operand, slots)};"),
                                line(f"if !matches!({slot}, Value::Nil) {{"),
                                "    " + return_value(slot), line("}")])
            return out + self.emit(operands[-1], slots, indent)
        if self.name in tail_regions and isinstance(form, list) and form[0] == "case":
            _, key, *arms = form
            slot = self.slot()
            out = [line(f"let {slot} = {self.expr(key, slots)};")]
            for tag, body in zip(arms[::2], arms[1::2]):
                assert isinstance(tag, str) and re.fullmatch(r"[A-Za-z][A-Za-z0-9-]*", tag)
                test = f"matches!(&{slot}, Value::Symbol(name) if name.as_ref() == {json.dumps(tag)})"
                out.extend([line(f"if {test} {{"), *self.emit(body, slots, indent+1), line("}")])
            default = arms[-1] if len(arms) % 2 else "nil"
            return out + self.emit(default, slots, indent)
        if self.name in tail_regions and isinstance(form, list):
            operator, *arguments = form
            if isinstance(operator, list) and operator[0] == "fn":
                _, names, body = operator
                assert isinstance(names, list) and len(names) == len(arguments)
                assert all(isinstance(name, str) and name != "." for name in names)
                nested = slots.copy()
                if self.borrow_fields:
                    out, fields = self.borrowed_fields(arguments, slots, indent)
                    nested.update(zip(names, fields))
                    return out + self.emit(body, nested, indent)
                out = []
                for name, arg in zip(names, arguments):
                    slot = self.slot()
                    out.append(line(f"let {slot} = {self.expr(arg, slots)};"))
                    nested[name] = slot
                return out + self.emit(body, nested, indent)
            if (operator == "apply" and operator in tail_regions[self.name]
                    and operator not in slots and len(arguments) == 2):
                # The private macro emits (rbel-host-call function arguments).
                # Only a sealed image can claim its unchanged expansion.
                target, values = (self.expr(arg, slots) for arg in arguments)
                return [
                    line(f"let callable = {target};"),
                    # Macros evaluate their expansion in the dispatcher's lexical scope.
                    line("if !matches!(callable, Value::Closure(_) | Value::Primitive(_)) { return Ok(None); }"),
                    line(f"let arguments = super::proper_list({values})?;"),
                    line("return Ok(Some(Step::Call(callable, arguments)));"),
                ]
            dynamic = isinstance(operator, list)
            if dynamic or (operator in tail_regions[self.name] and operator not in slots):
                if self.handoff:
                    # Preserve dynamic callees. For a static edge the
                    # destination checks the named live attachment.
                    assert arguments[-1] == "m"
                    arguments = arguments[:-1]
                try:
                    values = ", ".join(self.expr(arg, slots) for arg in arguments)
                    if dynamic:
                        target = self.expr(operator, slots)
                    else:
                        lookup = f"evaluator.globals.get({json.dumps(operator)})"
                        missing = json.dumps("unbound symbol: " + operator)
                        target = f"{lookup}.ok_or({missing})?.clone()"
                except (TypeError, ValueError):
                    return [line("return Ok(None);")]
                if self.closure_tail:
                    assert not dynamic
                    select = [
                        line(f"let Some(callable @ Value::Closure(_)) = {lookup} else {{ return Ok(None); }};"),
                        line("let callable = callable.clone();"),
                    ]
                else:
                    select = [line(f"let callable = {target};")]
                if self.handoff:
                    if dynamic:
                        action = {2: "Invoke", 4: "Form"}[len(arguments)]
                        return [*select, line(f"return Ok(Some(Transfer::{action}(callable, [{values}])));")]
                    action = {("mev", 2): "Resume", ("vref", 4): "Lookup",
                              ("evcall", 4): "Operation"}.get((operator, len(arguments)))
                    if action:
                        return [line(f"return Ok(Some(Transfer::{action}([{values}])));")]
                    assert operator == "sigerr" and len(arguments) == 3
                    return [*select, line(f"return Ok(Some(Transfer::Signal(callable, [{values}])));")]
                return [*select, line(f"return Ok(Some(Step::Call(callable, vec![{values}])));")]
        if isinstance(form, list) and form[0] == self.name:
            values = [self.expr(arg,slots) for arg in form[1:]]
            assert len(values) == len(self.params)
            changed = [(k,v) for k,v in zip(self.params.values(),values) if v != k + ".clone()"]
            if len(changed) == 1:
                return [line(f"{changed[0][0]} = {changed[0][1]};"), line("continue;")]
            names = ", ".join(k for k,v in changed)
            data = ", ".join(v for k,v in changed)
            return [line(f"({names}) = ({data});"), line("continue;")]
        if self.predicate:
            return [return_value(self.test(form, slots))]
        if self.destructured:
            count = self.destructured
            if form == "nil":
                return [line("return Ok(None);")]
            assert form[0] == "list" and len(form[1:]) <= count
            fields = [self.expr(field, slots) for field in form[1:]]
            fields += ["Value::Nil"] * (count - len(fields))
            return [line(f"return Ok(Some([{', '.join(fields)}]));")]
        result = self.expr(form, slots)
        if result.startswith("return "):
            return [line(result + ";")]
        return [return_value(result)]

    def reversed_accumulator(self, form):
        if isinstance(form, list) and form[0] == "if":
            form = lower_if(form[1:])
        if not isinstance(form, list) or form[0] != "rbel-branch":
            return None
        _, condition, stop, recur = form
        if not isinstance(recur, list) or recur[0] != self.name:
            return None
        names = list(self.params)
        args = recur[1:]
        if len(args) != len(names) or not names:
            return None
        accumulator = names[-1]
        terminal = ["repl-reverse", accumulator]
        if not includes(stop, "repl-reverse") or includes(condition, accumulator):
            return None
        replacement = replace_form(stop, terminal, "captured-list")
        if replacement == stop or includes(replacement, accumulator):
            return None
        join = args[-1]
        if not isinstance(join, list) or len(join) != 3 or join[0] != "join" or join[2] != accumulator:
            return None
        item = join[1]
        if includes(item, accumulator) or any(includes(arg, accumulator) for arg in args[:-1]):
            return None
        remaining = {name:self.params[name] for name in names[:-1]}
        capture = self.slot()
        pending = self.slot()
        items = self.slot()
        output = {**remaining, "captured-list": capture}
        captures = []
        for name, arg in zip(names[:-1], args[:-1]):
            slot = self.params[name]
            compiled = self.expr(arg, remaining)
            if compiled != slot + ".clone()":
                captures.append((slot, compiled))
        bindings = ", ".join(slot for slot, _ in captures)
        temporaries = [self.slot() for _ in captures]
        operations = ", ".join(temporaries)
        item_expression = self.expr(item, remaining)
        updates = [f"        let {slot} = {value};" for slot, (_, value) in zip(temporaries, captures)]
        if len(captures) == 1:
            (cursor, next_expression), = captures
            if next_expression == f"cdr(&{cursor})?" and item_expression == f"car(&{cursor})?":
                head = self.slot()
                next_slot = temporaries[0]
                updates = [
                    f"        let ({head}, {next_slot}) = match &{cursor} {{",
                    "            Value::Pair(pair) => pair.borrow().clone(),",
                    f"            _ => {{ let next = {next_expression}; ({item_expression}, next) }},",
                    "        };",
                ]
                item_expression = head
        return [f"    let mut {pending} = Vec::with_capacity(16);",
                "    loop {",
                f"        if {self.test(condition, remaining)} {{",
                f"            let {items} = Value::list({pending}.into_iter(), Value::Nil);",
                f"            let {capture} = rbel_repl_reverse_onto(evaluator, &[{self.params[accumulator]}.clone(), {items}])?;",
                *self.emit(replacement, output, 3),
                "        }",
                *updates,
                f"        {pending}.push({item_expression});",
                f"        ({bindings}) = ({operations});",
                "    }"]

    def identity_rows(self, form):
        # A successful identity test returns the same live row. A miss
        # uses its link's tail immediately, with no intervening operation.
        if (not self.borrow_inspection or self.predicate or self.destructured
                or self.rest is not None or self.handoff or self.closure_tail
                or self.name in tail_regions or self.borrow_fields
                or tuple(self.params.values()) != ("v_0", "v_1")):
            return False
        key, rows = self.params
        operators = {"if", "id", "nil", "no", "car", "cdr"}
        if operators.intersection((key, rows, self.name)) or self.name in self.params:
            return False
        for empty in (["id", rows, "nil"], ["no", rows]):
            if form == ["if", empty, "nil",
                        ["id", key, ["car", ["car", rows]]], ["car", rows],
                        [self.name, key, ["cdr", rows]]]:
                return True
        return False

    def borrowed_walk(self, form):
        # A pure tail call that advances just one cdr can borrow a short
        # run of links. Bound the borrow depth even on very long spines.
        share_row = self.identity_rows(form)
        params = list(self.params)
        cursor = params[-1]
        recur = [self.name, *params[:-1], ["cdr", cursor]]
        exits = []
        while form != recur:
            if form[0] == "if":
                form = lower_if(form[1:])
            if self.predicate and form[0] in ("and", "or"):
                op, test, rest = form
                form = ["rbel-branch", test, rest, "nil"] if op == "and" else ["rbel-branch", test, "t", rest]
            branch, condition, yes, no = form
            assert branch == "rbel-branch" and not includes(condition, self.name)
            if includes(yes, self.name):
                condition, yes, no = ["no", condition], no, yes
            assert not includes(yes, self.name)
            exits.append((condition, yes))
            form = no
        # In particular a nil cdr never has to advance.
        assert not {"no", "id", "nil", "cdr"}.intersection(params)
        assert exits[0][0] in (["no", cursor], ["id", cursor, "nil"])
        if share_row:
            exits.pop()  # Emit the identity test under the live link borrow below.
        slots = {name: f"args[{i}]" for i, name in enumerate(params[:-1])}
        slots[cursor] = "(*cursor)"
        start = "input" if self.predicate else f"&args[{len(params)-1}]"
        out = [f"    let mut start = {start};", "    let mut remainder;", "    loop {",
               "        remainder = {", "            let cursor = start;"]
        for _ in range(4):
            for condition, result in exits:
                test = ("matches!(cursor, Value::Nil)" if condition == ["id", cursor, "nil"]
                        else self.test(condition, slots))
                value = (self.test if self.predicate else self.expr)(result, slots)
                out.append(f"            if {test} {{ return Ok({value}); }}")
            out.extend([
                '            let Value::Pair(link) = cursor else { return Err("expected a pair".into()); };',
                '            let fields = link.borrow();',
            ])
            if share_row:
                out.append("            if identical_head(&args[0], &fields.0)? { return Ok(fields.0.clone()); }")
            out.append("            let cursor = &fields.1;")
        return out + ["            cursor.clone()", "        };", "        start = &remainder;", "    }"]

    def inspection(self, form):
        self.read_only = self.predicate = True
        assert len(self.params) == 1
        name = call_name(self.name)
        if includes(form, self.name):
            body = self.borrowed_walk(form)
        else:
            slots = {next(iter(self.params)): "(*input)"}
            body = [f"    Ok({self.test(form, slots)})"]
        return ["#[inline]", "#[allow(unused_variables, unused_parens)]",
                f"fn {name}_predicate(evaluator: &Evaluator, input: &Value) -> Result<bool> {{",
                *body, "}", ""]

    def bounded_pair_fold(self, form):
        # The private argument slice already has the exact arity and
        # order of a fresh proper rest list. Fold complete adjacent pairs
        # from the right when no rest link escapes into the result.
        xs = self.rest
        if (xs is None or self.name in tail_regions or xs in
                ("nil", "id", "car", "cdr", "join", "lit", "rbel-branch", "rbel-host-call")):
            return None
        if not (isinstance(form, list) and len(form) == 4 and
                isinstance(form[3], list) and len(form[3]) == 4):
            return None
        step = form[3][3]
        if not (isinstance(step, list) and len(step) == 3):
            return None
        tag = step[1]
        if not (isinstance(tag, list) and len(tag) == 2 and tag[0] == "cdr" and
                isinstance(tag[1], list) and len(tag[1]) == 3 and tag[1][:2] == ["lit", "."] and
                isinstance(tag[1][2], str)):
            return None
        first, rest = ["car", xs], ["cdr", xs]
        recurse = ["rbel-host-call", self.name, ["cdr", rest]]
        result = ["join", tag, ["join", first,
                  ["join", ["car", rest], ["join", recurse, "nil"]]]]
        if form != ["rbel-branch", ["id", xs, "nil"], "nil",
                    ["rbel-branch", ["id", rest, "nil"], first, result]]:
            return None
        return [
            "    let pairs = args.chunks_exact(2);",
            "    let mut tail = pairs.remainder().first().cloned().unwrap_or(Value::Nil);",
            "    for pair in pairs.rev() {",
            f"        tail = list([{self.expr(tag, self.params)}, pair[0].clone(), pair[1].clone(), tail]);",
            "    }",
            "    Ok(tail)",
        ]

    def bounded_characters(self, form):
        # Only the positive branch of this pure walk is reusable. Both
        # arguments are evaluated and the final cdr of the budget matters.
        if (not self.borrow_inspection or self.predicate or self.destructured
                or self.rest is not None or self.handoff or self.name in tail_regions
                or self.borrow_fields or len(self.params) != 2):
            return False
        data, fuel = self.params
        operators = {"if", "no", "t", "nil", "and", "pair", "char", "car", "cdr"}
        if operators.intersection((data, fuel, self.name)) or self.name in self.params:
            return False
        return form == ["if", ["no", data], "t",
                        ["and", fuel, ["pair", data], ["char", ["car", data]]],
                        [self.name, ["cdr", data], ["cdr", fuel]]]

    def render(self, form, predicate=False, destructured=False):
        self.predicate = predicate
        self.paths = dict(string_paths(form))
        self.destructured = reader_results[self.name] if destructured is True else destructured
        borrow_walk = self.identity_rows(form) or (self.borrow_inspection and self.name == "bootstrap-global-cell")
        if borrow_walk:
            body = self.borrowed_walk(form)
        elif self.borrow_fields:
            slots = {name: f"args[{i}]" for i, name in enumerate(self.params)}
            body = self.emit(form, slots, 1)
        else:
            body = self.reversed_accumulator(form) or ["    loop {", *self.emit(form, self.params, 2), "    }"]
        if self.name == "rbel/repl-run-example":
            body.insert(0, "    let initial_dependencies = evaluator.compiler_dependencies();")
        result_type = "Option<Step>" if self.name in tail_regions else "Value"
        name = call_name(self.name)
        if self.handoff:
            name = f"handoff_{name}"
            result_type = "Option<Transfer>"
        if predicate:
            assert not self.rest and self.name not in tail_regions
            name = f"{name}_predicate"
            result_type = "bool"
        if destructured:
            assert not predicate
            name = f"{name}_result"
            count = self.destructured
            result_type = f"Option<[Value; {count}]>"
        out = ["#[allow(unused_variables, unused_mut, unused_parens, clippy::never_loop)]",
               f"fn {name}(evaluator: &mut Evaluator, args: &[Value]) -> Result<{result_type}> {{"]
        if self.rest is not None:
            if folded := self.bounded_pair_fold(form):
                return out + folded + ["}", ""]
            function = call_name(self.name)
            out.extend([
                f"    {function}_rest(evaluator, list(args.iter().cloned()))",
                "}", "",
                "#[allow(unused_variables, unused_mut, unused_parens, clippy::never_loop)]",
                f"fn {function}_rest(evaluator: &mut Evaluator, mut v_0: Value) -> Result<{result_type}> {{",
            ])
            return out + body + ["}", ""]
        if self.name == "ev" and not self.handoff:
            out.extend([
                "    if let Some(step) = try_source_body_expression(evaluator, args) {",
                "        return Ok(Some(step));",
                "    }",
            ])
        if self.name == "rbel/gets-text-entry":
            out.extend([
                "    #[cfg(rbel_startup_images)]",
                "    if let Some(entry) = try_indexed_text_entry(evaluator, args) {",
                "        return Ok(entry);",
                "    }",
            ])
        if self.name == "public-plan-cell":
            assert list(self.params) == ["key", "entries", "fuel"]
            assert form == ["if", ["no", "entries"], "nil", ["no", "fuel"],
                            ["err", "'public-plan-lookup-budget"],
                            ["id", "key", ["car", ["car", "entries"]]], ["car", "entries"],
                            ["public-plan-cell", "key", ["cdr", "entries"], ["cdr", "fuel"]]]
            out.extend([
                "    if PUBLIC_LOOKUP_FUEL.with(|fuel| identical(&args[2], fuel)) {",
                "        if let Some(cell) = evaluator.compiler_public_cell(&args[0], &args[1], PUBLIC_LOOKUP_LIMIT) {",
                "            return Ok(cell);",
                "        }",
                "    }",
            ])
        if self.borrow_fields or borrow_walk:
            return out + body + ["}", ""]
        initial = [f"    let mut {slot} = args[{i}].clone();" for i, slot in enumerate(self.params.values())]
        if self.bounded_characters(form):
            original = initial + body
            return out + [
                "    fn fresh(evaluator: &mut Evaluator, args: &[Value]) -> Result<Value> {",
                *("    " + line for line in original),
                "    }",
                "    #[cfg(rbel_startup_images)]",
                f"    {{ TextChecks::inspect(evaluator, args, fresh, || {constant('t')}) }}",
                "    #[cfg(not(rbel_startup_images))]",
                "    { fresh(evaluator, args) }",
                "}", "",
            ]
        return out + initial + body + ["}", ""]

def lower_symbol_span(params, form):
    assert len(params) == 2
    source, reversed_chars = params
    branch, condition, stop, continuation = lower_if(form[1:])
    assert form[0] == "if" and branch == "rbel-branch"
    assert stop == ["join", ["repl-reverse", reversed_chars], ["join", source, "nil"]]
    assert continuation[0] == "rbel/repl-word-span" and continuation[2][0] == "join"
    _, item, previous = continuation[2]
    assert previous == reversed_chars and not includes(item, reversed_chars)
    assert not includes(condition, reversed_chars) and not includes(continuation[1], reversed_chars)
    env = Lower("rbel/repl-word-span-symbol", params)
    slots = {source: "cursor"}
    return [
        "fn rbel_repl_word_span_symbol(evaluator: &mut Evaluator, args: &[Value]) -> Result<Value> {",
        "    let initial = match &args[1] {",
        "        Value::Nil => None,",
        "        Value::Pair(pair) => match &*pair.borrow() {",
        "            (Value::Character(c), Value::Nil) => Some(*c),",
        "            _ => return symbol_span_fallback(evaluator, args),",
        "        },",
        "        _ => return symbol_span_fallback(evaluator, args),",
        "    };",
        "    let mut chars = String::new();",
        "    chars.extend(initial);",
        "    let mut cursor = args[0].clone();",
        f"    while !({env.test(condition, slots)}) {{",
        f"        let next = {env.expr(continuation[1], slots)};",
        f"        match {env.expr(item, slots)} {{",
        "            Value::Character(c) => chars.push(c),",
        "            _ => return symbol_span_fallback(evaluator, args),",
        "        }",
        "        cursor = next;",
        "    }",
        "    let symbol = super::super::super::document_repl::read_symbol(&chars);",
        "    Ok(Value::pair(symbol, Value::pair(cursor, Value::Nil)))",
        "}",
        "fn symbol_span_fallback(evaluator: &mut Evaluator, args: &[Value]) -> Result<Value> {",
        "    let parsed = rbel_repl_word_span(evaluator, args)?;",
        "    let word = car(&parsed)?;",
        f"    let symbol = host(evaluator, &[{constant('symbol')}, word])?;",
        "    Ok(Value::pair(symbol, cdr(&parsed)?))",
        "}", "",
    ]

# The lowering rules use these macro and fallback semantics.
REFERENCE_SOURCES = {
    'bel.rbel.md': '572501e28e2436ad141f9a77f5b66d4bc68a083e8d10df29d236dffd4c9283a7',
    'bootstrap-reference-overrides.bel': '70a30677fcd58307ad5ef2c3680884c77f573f75234c9e1cd1cd2b709b22862e',
    'bootstrap-core.bel': '6bc240cc9ba8c144f45acd154a2e5ab87bd0cba3595db13545d90d11def59418',
    'bootstrap-patterns.bel': '853f34cd3b6f07cc1717541a1dbbf0b1d5268c2ef2fc6dc5dbb144b3d3727d2e',
    'bootstrap-control.bel': '013a49115152896307a42759a84ef0d6655cb42f1029e24880d211ee676ca691',
}

REFERENCE_FORMS = {
    ('def', 'rbel/evaluate-form'): '7333e478c85dd81c93f2dbdf15fbfb6475a3abe1dfd385b9f5a98cd775dc92d6',
    ('def', 'rbel/example-result'): 'de19b564faa9872a80d2bf197a1324f399a2d1ed2b1cdc75af11b4c9858fccf3',
    ('def', 'rbel/repl-render'): '3c76f67acc89ede384f21ca7ed22580c740763d7dff7094f09bfbef6bff0b120',
    ('def', 'rbel/reader-close'): '538cbc013f62d3cf99c7b68d170acc54ed6bc2c7eb6590a6edccf85f539f58e2',
    ('def', 'rbel/reader-deliver'): 'e779ea46c31995871258403b935a0e87affd67eca2c34823395f8b876a9bd4c7',
    ('def', 'rbel/reader-character'): 'f65a6403955c96479ddf94a4a3cecd1097cb74874161d8c15d2df391644b4f70',
    ('def', 'rbel/reader-string'): '569d08a30ccbeeb640509ad96f6738d28ed83d66f20ec9a35af0a6cafda8b3fe',
    ('set', 'rbel/repl-bind-fields'): '331d36e46286e5de80b49116dc0c7e7b5c8d1a7b41612f2ed90d134e97685a3e',
    ('set', 'rbel/repl-let'): 'b236688a6ac5c5e6fb7fc009ab93d9497589ecd9595bef743ff3ca921231b268',
}


def verify_reference():
    for name, expected in REFERENCE_SOURCES.items():
        actual = hashlib.sha256((root / "areas" / "rbel" / name).read_bytes()).hexdigest()
        if actual != expected:
            raise ValueError(f"{name} changed")
    sources = [(root / path).read_text(encoding="utf-8") for path in paths]
    for (operator, name), expected in REFERENCE_FORMS.items():
        marker = f"({operator} {name}"
        forms = [
            parse(iter(tokens(s[match.start():])))
            for s in sources
            if (match := re.search(re.escape(marker) + r"(?=\s|\))", s))
        ]
        if len(forms) != 1 or hashlib.sha256(syntax(forms[0]).encode()).hexdigest() != expected:
            raise ValueError(f"the compiler dependency {name} changed")


def query_links(predicate_loop):
    """Forward actual processed operands into a captured suffix predicate."""
    if predicate_loop == "None" or not inspection_enabled.get():
        return False
    # The generated table also checks the active restored closures against
    # these sources and verifies their empty lexical environments.
    for name, parameters, body in (
        ("in", "(x . ys)", "(mem x ys)"),
        ("mem", "(x ys . options)", "(let f (if options (car options) =) (some [f _ x] ys))"),
        ("get", "(k kvs . options)", "(let f (if options (car options) =) (find [f (car _) k] kvs))"),
        ("find", "(f xs)", "(let match (some f xs) (if match (car match)))"),
    ):
        actual, expression = read_active_reference(name)
        if syntax(actual) != parameters or syntax(expression) != body:
            return False
    return True


def lower_lookup(params, body):
    expected = "(let f (if options (car options) =) (find [f (car _) k] kvs))"
    assert params == ["k", "kvs", ".", "options"] and syntax(body) == expected
    return [
        "fn try_get(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {",
        "    if let [key @ (Value::Nil | Value::Symbol(_) | Value::Character(_)), entries] = args {",
        "        if contains_compact_candidate(entries) { return compact_aware_atomic_get(key, entries); }",
        "    }",
        "    let identity_comparison = match args {",
        "        [Value::Nil | Value::Symbol(_) | Value::Character(_), _] => true,",
        "        [_, _, Value::Primitive(Primitive::Id)] => true,",
        "        _ => false,",
        "    };",
        "    if identity_comparison {",
        "        if let Some(cell) = evaluator.public_cell(&args[0], &args[1]) {",
        "            return Ok(Some(Step::Done(cell)));",
        "        }",
        "        bootstrap_global_cell(evaluator, &args[..2]).map(|value| Some(Step::Done(value)))",
        "    } else {",
        "        Ok(None)",
        "    }",
        "}", "",
    ]


def read_optimizer_helper(name, file="bootstrap-optimizer.bel"):
    optimizer = (root / "areas" / "rbel" / file).read_text()
    marker = re.search(r"(?m)^\(def " + re.escape(name) + r"(?=\s)", optimizer)
    assert marker is not None, name
    op, symbol, parameters, helper = parse(iter(tokens(optimizer[marker.start():])))
    assert (op, symbol) == ("def", name)
    return parameters, helper


def lower_optimizer_helper(name, file="bootstrap-optimizer.bel"):
    parameters, helper = read_optimizer_helper(name, file)
    lower = Lower(name, parameters,
                  internal_errors=file in ("public-optimizer.bel", "public-regions.bel"))
    code = lower.render(helper)
    if lower.literals:
        raise ValueError(f"{name} needs a registered closure for its literal slots")
    return code


def lower_canonical_binding():
    # Project a single-argument application into its consumer. Keep the
    # public expander unchanged for unknown or suspended initializers.
    params, body = read_optimizer_helper("rbel/expand-canonical-macro", "bootstrap-io.bel")
    decline = [
        "#[cfg(rbel_startup_images)]",
        "fn canonical_binding_result(_: &mut Evaluator, _: &[Value]) -> Result<Option<[Value; 5]>> {",
        "    Ok(None)",
        "}", "",
    ]
    if params != ["mac", "args"] or len(body) < 7 or body[0] != "if":
        return decline
    let_test, direct, with_test, _, nested_test, nested = body[1:7]
    if [let_test, with_test, nested_test] != [
        ["id", "mac", "rbel/canonical-" + name] for name in ("let", "with", "withs")
    ]:
        return decline
    if syntax(direct) != (
        "(if (and (pair args) (pair (cdr args))) "
        "(list (list (join 'fn (join (list (car args)) (rbel/copy-expansion-spine (cddr args)))) (cadr args))))"
    ) or syntax(nested) != (
        "(if (pair args) (let parms (car args) (if (no parms) "
        "(list (join 'do (rbel/copy-expansion-spine (cdr args)))) "
        "(and (pair parms) (or (no (cdr parms)) (pair (cdr parms)))) "
        "(list (list 'let (car parms) (cadr parms) "
        "(join 'withs (join (cddr parms) (rbel/copy-expansion-spine (cdr args)))))))))"
    ):
        return decline

    # Copying a freshly constructed singleton yields another singleton
    # with the original element, provided both helper bodies still match.
    if read_optimizer_helper("rbel/copy-expansion-spine", "bootstrap-io.bel") != (
        ["xs"], ["rbel/expansion-reverse", ["rbel/expansion-reverse", "xs", "nil"], "nil"]
    ) or read_optimizer_helper("rbel/expansion-reverse", "bootstrap-io.bel") != (
        ["xs", "tail"], ["if", "xs", ["rbel/expansion-reverse", ["cdr", "xs"],
                       ["join", ["car", "xs"], "tail"]], "tail"]
    ):
        return decline

    # Destructure the direct call and substitute the freshly generated
    # let operands into that same arm for the nested case. Its copied
    # body and parameter spine are still real, fresh Bel values.
    _, fn, (_, pattern, bodies) = direct[2][1][1]
    init = direct[2][1][2]
    projected = ["if", direct[1], ["list", "nil", fn, pattern, bodies, init]]
    _, _, (_, name, parms, branch) = nested
    _, let, key, arg, tail = branch[4][1]
    fields = ["list", let, fn, ["list", key], ["list", tail], arg]
    nested = ["if", nested[1], ["let", name, parms,
              ["if", branch[1], "nil", branch[3], fields]]]
    selected = ["if", let_test, projected, with_test, "nil", nested_test, nested]
    lower = Lower("canonical_binding", params)
    out = lower.render(selected, destructured=5)
    assert not lower.literals
    return ["#[cfg(rbel_startup_images)]", *out]


def lower_inwhere(params, body):
    assert params == ["s"]
    assert syntax(body) == "(let e (car (car s)) (and (begins e (list smark 'loc)) (cddr e)))"
    return lower_optimizer_helper("bootstrap-location-tail") + [
        "fn try_inwhere(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {",
        '    let Some(marker) = evaluator.globals.get("smark").cloned() else { return Ok(None); };',
        "    match bootstrap_location_tail(evaluator, &[args[0].clone(), marker]) {",
        "        Ok(Value::Pair(result)) => Ok(Some(Step::Done(result.borrow().0.clone()))),",
        "        _ => Ok(None),",
        "    }",
        "}", "",
    ]


def lower_binding(params, body):
    assert params == ["v", "s"]
    assert syntax(body) == "(get v (map caddr (keep [begins _ (list smark 'bind) id] (map car s))) id)"
    return []


def lower_live_lookup(params, body):
    assert params == ["e", "a", "s", "g"]
    assert syntax(body) == (
        "(or (binding e s) (get e a id) (get e g id) (case e scope (cons e a) globe (cons e g)))"
    )
    return []


def lower_binary_equal(params, body):
    assert params == "args"
    assert body == [
        "if", ["no", ["cdr", "args"]], "t",
        ["some", "atom", "args"],
        ["all", "[id", "_", ["car", "args"], "]", ["cdr", "args"]],
        ["and", ["apply", "=", ["map", "car", "args"]],
         ["apply", "=", ["map", "cdr", "args"]]],
    ]
    return lower_optimizer_helper("bootstrap-binary-equal") + [
        "thread_local! { static BINARY_EQUAL_FUEL: Value = list(std::iter::repeat_n(Value::Nil, 1024)); }",
        "fn try_binary_equal(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {",
        "    if !evaluator.trusted_bundled_dependencies_current() { return Ok(None); }",
        "    let [left, right] = args else { return Ok(None); };",
        "    let input = [left.clone(), right.clone(), Value::Nil, BINARY_EQUAL_FUEL.with(Clone::clone)];",
        "    match bootstrap_binary_equal(evaluator, &input) {",
        "        Ok(Value::Pair(answer)) => Ok(Some(Step::Done(answer.borrow().0.clone()))),",
        "        _ => Ok(None),",
        "    }",
        "}", "",
    ]


def lower_some_no_one(params, body):
    if params != ["f", "xs"] or syntax(body) != "(if (no xs) nil (f (car xs)) xs (some f (cdr xs)))":
        return None
    return [
        "fn try_some_no_one(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {",
        "    // A peer can fill this shared conditional at a present or future revision.",
        "    #[cfg(rbel_startup_images)]",
        "    if !evaluator.private_controls_current() { return Ok(None); }",
        "    let [callback, items @ Value::Pair(pair)] = args else { return Ok(None); };",
        "    let fields = pair.borrow();",
        "    if !matches!(fields.1, Value::Nil) || !evaluator.trusted_bundled_dependencies_current() {",
        "        return Ok(None);",
        "    }",
        '    let Some(predicate) = evaluator.globals.get("no") else { return Ok(None); };',
        "    if !identical(callback, predicate) { return Ok(None); }",
        "    let result = if matches!(fields.0, Value::Nil) { items.clone() } else { Value::Nil };",
        "    Ok(Some(Step::Done(result)))",
        "}", "",
    ]


def lower_fresh_rest(params, body):
    assert isinstance(params, str) and params not in ("nil", "append")
    assert body == ["append", params, "nil"]
    return [
        "fn try_fresh_rest(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {",
        "    // Append reads a private conditional even when used through list.",
        "    #[cfg(rbel_startup_images)]",
        "    if !evaluator.list_controls_current() { return Ok(None); }",
        "    if !evaluator.trusted_bundled_dependencies_current() { return Ok(None); }",
        '    let Some(Value::Closure(append)) = evaluator.globals.get("append") else { return Ok(None); };',
        "    let Some(plan) = append.aot.get() else { return Ok(None); };",
        "    if plan.dependencies != evaluator.compiler_dependencies()",
        "        || !(plan.arity.0..=plan.arity.1).contains(&2)",
        "        || !std::ptr::fn_addr_eq(plan.code, try_append as Native)",
        "    { return Ok(None); }",
        "    Ok(Some(Step::Done(list(args.iter().cloned()))))",
        "}", "",
    ]


def lower_append(params, body):
    assert params == "args"
    assert body == [
        "if", ["no", ["cdr", "args"]], ["car", "args"],
        ["no", ["car", "args"]], ["apply", "append", ["cdr", "args"]],
        ["cons", ["car", ["car", "args"]],
         ["apply", "append", ["cdr", ["car", "args"]], ["cdr", "args"]]],
    ]
    out = lower_optimizer_helper("bootstrap-reverse-onto", "bootstrap-words.bel")
    out.extend(lower_optimizer_helper("bootstrap-append-prefixes"))
    return out + [
        "thread_local! { static APPEND_SCAN_FUEL: Value = list(std::iter::repeat_n(Value::Nil, 2048)); }",
        "fn try_append(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {",
        "    // Append reads a private conditional even when used through list.",
        "    #[cfg(rbel_startup_images)]",
        "    if !evaluator.list_controls_current() { return Ok(None); }",
        "    let Some((tail, prefixes)) = args.split_last() else { return Ok(Some(Step::Done(Value::Nil))); };",
        "    let Some((front, pending)) = prefixes.split_first() else { return Ok(Some(Step::Done(tail.clone()))); };",
        "    let fuel = APPEND_SCAN_FUEL.with(Clone::clone);",
        "    let input = [front.clone(), list(pending.iter().cloned()), tail.clone(), Value::Nil, fuel];",
        "    match bootstrap_append_prefixes(evaluator, &input) {",
        "        Ok(Value::Pair(result)) => Ok(Some(Step::Done(result.borrow().0.clone()))),",
        "        _ => Ok(None),",
        "    }",
        "}", "",
    ]


def lower_host_expand_pattern_fn(params, body):
    assert params == ["parameters", "body"]
    assert body == [
        "if", ["bootstrap-parameter-list-p", "parameters"],
        ["bootstrap-expand-fn", "parameters", "body"],
        ["let", "args", ["host-fresh-name", "'rbel/arguments", ["list", "parameters", "body"]],
         ["list", "'rbel-closure", "args", ["host-pattern-bind", "parameters", "args", "body"]]],
    ]
    out = lower_optimizer_helper("bootstrap-simple-fn-expansion")
    return out + [
        "thread_local! { static SIMPLE_FN_SCAN_FUEL: Value = list(std::iter::repeat_n(Value::Nil, 12)); }",
        "fn try_host_expand_pattern_fn(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {",
        "    let [parameters, body] = args else { return Ok(None); };",
        "    if !evaluator.library.canonical_host_if(&evaluator.globals) { return Ok(None); }",
        "    let input = [parameters.clone(), parameters.clone(), body.clone(), SIMPLE_FN_SCAN_FUEL.with(Clone::clone)];",
        "    match bootstrap_simple_fn_expansion(evaluator, &input) {",
        "        Ok(result) if !matches!(result, Value::Nil) => Ok(Some(Step::Done(result))),",
        "        _ => Ok(None),",
        "    }",
        "}", "",
    ]


def lower_fold(params, body):
    assert params == ["function", "state", "items"]
    assert syntax(body) == "(if items (repl-fold function (function state (car items)) (cdr items)) state)"
    return []


def lower_alphabetic_word(params, body):
    assert params == ["cursor", "fuel", "reversed"]
    assert syntax(body) == (
        "(if (or (no fuel) (no (rbel/alphabetic-character (car cursor)))) "
        "(let word (repl-reverse reversed) "
        "(if (and word (rbel/repl-break (car cursor))) (list (rbel/repl-host 'symbol word) cursor))) "
        "(rbel/read-alphabetic-word (cdr cursor) (cdr fuel) (join (car cursor) reversed)))"
    )
    original = "rbel/read-alphabetic-word"
    general = f"{original}-general"
    out = Lower(general, params).render(replace_form(body, original, general))
    return out + [
        "fn rbel_read_alphabetic_word(evaluator: &mut Evaluator, args: &[Value]) -> Result<Value> {",
        "    if !matches!(args[2], Value::Nil) { return rbel_read_alphabetic_word_general(evaluator, args); }",
        "    if matches!(args[1], Value::Nil) { return Ok(Value::Nil); }",
        "    let mut text = String::new();",
        "    let mut cursor = args[0].clone();",
        "    let mut fuel = args[1].clone();",
        "    loop {",
        "        let value = car(&cursor)?;",
        "        if matches!(fuel, Value::Nil) || !rbel_alphabetic_character_predicate(evaluator, &[value.clone()])? {",
        "            return if !text.is_empty() && rbel_repl_break_predicate(evaluator, &[value])? {",
        "                let word = super::super::super::document_repl::read_symbol(&text);",
        "                Ok(list([word, cursor]))",
        "            } else {",
        "                Ok(Value::Nil)",
        "            };",
        "        }",
        "        let Value::Character(character) = value else { return rbel_read_alphabetic_word_general(evaluator, args) };",
        "        text.push(character);",
        "        cursor = cdr(&cursor)?;",
        "        fuel = cdr(&fuel)?;",
        "    }",
        "}",
        "fn try_rbel_read_alphabetic_word(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {",
        "    rbel_read_alphabetic_word(evaluator, args).map(|value| Some(Step::Done(value)))",
        "}", "",
    ]


def lower_reader_form(params, body):
    assert params == ["source", "budget"]
    assert syntax(body) == "(rbel/reader-iterate (list source (list (list 'root (join nil nil))) budget nil))"
    out = Lower("rbel/reader-form-general", params).render(body)
    return out + [
        "fn rbel_reader_form_result(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<[Value; 3]>> {",
        "    if let Ok(Some(result)) = rbel_read_ordinary_atom_result(evaluator, args) {",
        "        return Ok(Some(result));",
        "    }",
        "    let parsed = rbel_reader_form_general(evaluator, args)?;",
        "    let remaining = cdr(&parsed)?;",
        "    Ok(Some([car(&parsed)?, car(&remaining)?, car(&cdr(&remaining)?)?]))",
        "}",
        "fn rbel_reader_form(evaluator: &mut Evaluator, args: &[Value]) -> Result<Value> {",
        "    match rbel_read_ordinary_atom(evaluator, args) {",
        "        Ok(result @ Value::Pair(_)) => Ok(result),",
        "        _ => rbel_reader_form_general(evaluator, args),",
        "    }",
        "}",
        "fn try_rbel_reader_form(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {",
        "    rbel_reader_form(evaluator, args).map(|value| Some(Step::Done(value)))",
        "}", "",
    ]


def lower_repl_split_lines(params, body):
    assert params == ["source", "chunks"]
    assert syntax(body) == "(rbel/repl-let (plain candidate) (rbel/repl-plain-run source source nil nil t) (if candidate (rbel/repl-let (line rest) (rbel/repl-line (car candidate) (cdr candidate) nil) (let text (repl-reverse line) (rbel/repl-split-lines rest (join (list text (rbel/repl-words text nil)) (rbel/repl-text-chunk plain chunks))))) (repl-reverse (rbel/repl-text-chunk plain chunks))))"
    out = lower_optimizer_helper("rbel/repl-next-fence", "bootstrap-words.bel")
    out += lower_optimizer_helper("rbel/repl-split-cursors", "bootstrap-words.bel")
    return out + [
        "use self::rbel_repl_split_cursors as rbel_repl_split_lines;",
        "fn try_rbel_repl_split_lines(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {",
        "    rbel_repl_split_lines(evaluator, args).map(|value| Some(Step::Done(value)))",
        "}", "",
    ]


def lower_symbol_tree_scan(name, params, body):
    if not isinstance(params, list) or len(params) != 2 or not all(isinstance(item, str) for item in params):
        return []
    needle, tree = params
    # Reader shorthand 'pair still calls the lexically resolved quote operator.
    operations = {"if", "id", "type", "car", "cdr", "quote", "t", "nil", name}
    if needle == tree or needle in operations or tree in operations:
        return []
    # A match must precede the type test, and each left branch precedes its right.
    expected = [
        "if", ["id", needle, tree], "t", ["id", ["type", tree], "'pair"],
        ["if", [name, needle, ["car", tree]], "t", [name, needle, ["cdr", tree]]],
    ]
    if body != expected:
        return []
    return [
        f"fn try_{call_name(name)}(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {{",
        "    if !evaluator.trusted_bundled_dependencies_current() { return Ok(None); }",
        "    let [needle @ Value::Symbol(_), tree] = args else { return Ok(None); };",
        "    let mut pending = Vec::new();",
        "    let mut current = tree.clone();",
        "    for _ in 0..256 {",
        '        if identical(needle, &current) { return Ok(Some(Step::Done(evaluator.globals["t"].clone()))); }',
        "        match current {",
        "            Value::Pair(pair) => {",
        "                // Leave room for the authored evaluator frames near the AOT depth ceiling.",
        "                if pending.len() == 16 { return Ok(None); }",
        "                let (left, right) = pair.borrow().clone();",
        "                pending.push(right);",
        "                current = left;",
        "            }",
        "            // These report pair type in Bel but cannot supply a car or cdr.",
        "            Value::Closure(_) | Value::Primitive(_) => return Ok(None),",
        "            _ => {",
        "                let Some(next) = pending.pop() else { return Ok(Some(Step::Done(Value::Nil))); };",
        "                current = next;",
        "            }",
        "        }",
        "    }",
        "    Ok(None)",
        "}", "",
    ]


def lower_identity_prefix(params, body):
    expected = ["let", "f", ["if", "options", ["car", "options"], "="],
                ["if", ["no", "pat"], "t", ["atom", "xs"], "nil",
                 ["f", ["car", "xs"], ["car", "pat"]],
                 ["begins", ["cdr", "xs"], ["cdr", "pat"], "f"], "nil"]]
    if params != ["xs", "pat", ".", "options"] or body != expected:
        return []
    return [
        "fn try_identity_prefix(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {",
        "    let [xs, pattern, Value::Primitive(Primitive::Id)] = args else { return Ok(None); };",
        "    if !identity_prefix_context_current(evaluator) { return Ok(None); }",
        "    let (mut xs, mut pattern) = (xs.clone(), pattern.clone());",
        "    for _ in 0..=8 {",
        '        if matches!(pattern, Value::Nil) { return Ok(Some(Step::Done(evaluator.globals["t"].clone()))); }',
        "        let Value::Pair(input) = xs else {",
        "            // Opaque callables report pair type to Bel and cannot supply a car.",
        "            return Ok(if matches!(xs, Value::Closure(_) | Value::Primitive(_)) { None }",
        "                else { Some(Step::Done(Value::Nil)) });",
        "        };",
        "        let Value::Pair(prefix) = pattern else { return Ok(None); };",
        "        let input = input.borrow();",
        "        let prefix = prefix.borrow();",
        "        if !identical(&input.0, &prefix.0) { return Ok(Some(Step::Done(Value::Nil))); }",
        "        xs = input.1.clone();",
        "        pattern = prefix.1.clone();",
        "    }",
        "    Ok(None)",
        "}", "",
    ]


def canonical_simple_fn_source():
    parameters, body = read_optimizer_helper("bootstrap-simple-fn-expansion")
    expected = (
        "(if (id (type remaining) 'symbol) "
        "(join 'rbel-closure (join parameters (join body nil))) "
        "(and fuel (id (type remaining) 'pair)) "
        "(let head (car remaining) (if (and head (id (type head) 'symbol)) "
        "(bootstrap-simple-fn-expansion (cdr remaining) parameters body (cdr fuel)))))"
    )
    return parameters == ["remaining", "parameters", "body", "fuel"] and syntax(body) == expected


# Fail closed if any source used to construct an embedded printer image changes.
# Update these reviewed digests only after validating printer semantics on the new sources.
PRS_IMAGE_SOURCES = {
    'areas/rbel/base.bel': '46e502413784f525056710991672da2b056e11fca3fcdf5d129caf522d7ccaa6',
    'areas/rbel/bel.rbel.md': '572501e28e2436ad141f9a77f5b66d4bc68a083e8d10df29d236dffd4c9283a7',
    'areas/rbel/bootstrap-reference-overrides.bel': '70a30677fcd58307ad5ef2c3680884c77f573f75234c9e1cd1cd2b709b22862e',
    'areas/rbel/bootstrap-arithmetic.bel': '7fd90d4a04514b823de454e87b0b102a71972255737cbf8f43ef8904b4bd775c',
    'areas/rbel/bootstrap-assignment.bel': '834ba6f96745c81f05fde6b2349df7d24bd4f4ee9e5d0b9040d1c6b9e4a7df8c',
    'areas/rbel/bootstrap-control.bel': '013a49115152896307a42759a84ef0d6655cb42f1029e24880d211ee676ca691',
    'areas/rbel/bootstrap-core.bel': '6bc240cc9ba8c144f45acd154a2e5ab87bd0cba3595db13545d90d11def59418',
    'areas/rbel/bootstrap-dispatch.bel': '6dc26a1e6f709655ffddfdb264ba046991dd43fe5629fef5d813fab6b35c545f',
    'areas/rbel/bootstrap-fences.bel': '2290d8c316a3840c3986724d97524f07938eca20fed5f60bc6e0d91d52081bcc',
    'areas/rbel/bootstrap-io.bel': '05cf85b52772086f8b1b82261e703d5c217d4a27d34f40fdc153f6207a16aba2',
    'areas/rbel/bootstrap-library.bel': '6ed8c491ed75c9ab7af16104350491687ae601cd203862a7d9021293019b17d4',
    'areas/rbel/bootstrap-numeric.bel': 'fef2f62324da153ce042ba06ebf1406cdbf8fb38a6f652d0e8d3486ccb1b6eab',
    'areas/rbel/bootstrap-optimizer.bel': '6bd8790638c367d138c52351858840468c49817574edffe551319595f32ea7b8',
    'areas/rbel/bootstrap-large-integers.bel': '22904a483133da186a96a7d6c0816b844430478e044656d1209edab9541a8f96',
    'areas/rbel/bootstrap-patterns.bel': '853f34cd3b6f07cc1717541a1dbbf0b1d5268c2ef2fc6dc5dbb144b3d3727d2e',
    'areas/rbel/bootstrap-sampling.bel': '3c956ce56d96953dc185b6acc341972f8e4c6fce88139c39211d69d0b961a4f4',
    'areas/rbel/bootstrap-sort.bel': '49698bb8c64124912e2759f893d136cd2ad85d35a9cc185f6cae91ca23e9719b',
    'areas/rbel/bootstrap-words.bel': '4a57d569d4ba880fa2301a0c46722bcb559e83f797b5dc3240ebbcba6f4cd77e',
    'areas/rbel/cli.rbel.md': 'e055a2cbf2447dc1eb531bd6dceda9f7dd8d54d238173a9a829c80cdccd19c45',
    'areas/rbel/public-optimizer.bel': '13e38af42bb2ef739b24bdfafdb0c636aa95d6fe4fff505d9ede22c954fcd96d',
    'areas/rbel/public-regions.bel': '7368fb7cc174856b331cf6d2ea10f76d8c0797e23e6d604c1601a904974bd2da',
    'areas/rbel/rbel.rbel.md': 'ad6ec0323bafce785817912b7021355faaf2a0820d07f5ea404f697ef4a49616',
    'areas/rbel/repl-reader.rbel.md': '27d39f8973c28d2e55e4290299ecddb9c574faf95ec5ce6862a565530141db92',
    'areas/rbel/repl-start.rbel.md': '59d02dd514832ac5bfe97d651cc5acf1a011bd3396475b0bab80ca8488e1e8f0',
    'areas/rbel/repl.rbel.md': 'c7e8d30b0cd725e85279adf41fa77d245aba581efe1b1fc0ab0813499edc9013',
    'areas/rbel/scratch.rbel.md': '32756bf65e4c8b64c5323d21701a202e78e9a02156c2a34c7f0f92950c9cb052',
    'areas/rbel/stdlib.rbel.md': '257d9a0cef32528578b19b000340996be5ebd930f752024ee332f3123e2946bb',
    'areas/rbel/stdlib/json/json.rbel.md': '623c29f972b1b954f001ea663cb5ca434e6a698e91a332067b01869db5af3e11',
    'areas/rbel/stdlib/json/schema.rbel.md': '0ca9d054f63f224e0863d5ae8f70893aeff4535783fbac264162e95f904a538d',
    'areas/rbel/subprocess.rbel.md': 'b5b18b48dc4fde4e59c1f3385099a72893d17e1ccad2692ca3865bb622c8ff06',
    'projects/cwp-launch/examples/document-edit/trace.rbel.md': 'fc47dfab1e74ebed56259e8f7ee951e83346ecadefe8c43d1340c4c5c405a10f',
}


def canonical_prs_image_sources():
    try:
        return all(hashlib.sha256((root / path).read_bytes()).hexdigest() == expected
                   for path, expected in PRS_IMAGE_SOURCES.items())
    except OSError:
        return False


def canonical_inspection(definitions):
    # read_defs can resolve a definition before reaching the pinned reference.
    # In particular the boolean no and caris tests assume canonical no and atom.
    # An alternate helper could also run Bel while a frame is borrowed.
    resolved = {name: (params, body) for name, params, body in definitions}
    names = (borrowed_tests - set(static_predicates.values())) | {"no", "cadr", "ev", "mev"}
    return all(resolved.get(name) == read_active_reference(name) for name in names)


def lower_handoffs(definitions, branch_body, entries):
    effective = {name: (params, body) for name, params, body in definitions}
    guard = "#[cfg(rbel_startup_images)]"
    decline = [guard, "const HANDOFF: Option<handoff::Entries> = None;"]
    if (not inspection_enabled.get() or effective.get("evmark") != read_active_reference("evmark")
            or effective.get("no") != (["x"], ["id", "x", "nil"])):
        return decline
    # Project the empty-queue branch of the scheduler. The nonempty
    # branch stays in the existing evaluator, including lock inspection.
    params, body = effective["mev"]
    if params != ["s", "r", "machine"] or not isinstance(body, list) or len(body) != 3:
        return decline
    fn, queue, globe = body
    if ([queue, globe] != [["car", "machine"], ["cadr", "machine"]]
            or not isinstance(fn, list) or len(fn) != 3 or fn[:2] != ["fn", ["p", "g"]]
            or not isinstance(fn[2], list)
            or fn[2][:-1] != ["if", ["no", "s"], ["if", "p", ["sched", "p", "g"], ["car", "r"]],
                              ["no", "p"], ["ev", "s", "r", ["list", "nil", "g"]]]):
        return decline
    def continuation_matches(form):
        if not isinstance(form, list):
            return False
        if form and form[0] == "fu":
            return form == ["fu", ["s", "r", "m"], ["if2", ["cdr", "es"], "a", "s", "r", "m"]]
        return any(continuation_matches(item) for item in form)

    # The caller proved there is exactly one branch continuation.
    if not continuation_matches(branch_body):
        return decline
    out = []
    for name in ("ev", "evmark"):
        params, body = effective[name]
        if params[-1] != "m":
            return decline
        # An omitted formal cannot be read by any generated expression.
        # Require explicit unmodified forwarding in every handoff below.
        lower = Lower(name, params[:-1], handoff=True)
        out.extend([guard, "#[inline]", *lower.render(body)])
        assert not lower.literals
    return out + [
        guard,
        "const HANDOFF: Option<handoff::Entries> = Some(handoff::Entries {",
        f"    entry: {entries['mev']}, expression: ({entries['ev']}, handoff_ev),",
        f"    marker: ({entries['evmark']}, handoff_evmark),",
        "});", "",
    ]


def render():
    verify_reference()
    definitions = list(read_defs())
    token = inspection_enabled.set(canonical_inspection(definitions))
    try:
        return render_definitions(definitions)
    finally:
        inspection_enabled.reset(token)


def generated_list_callers(definitions):
    # These generated calls can omit an entire list -> append -> cons ->
    # reduce path, including through another generated function or a
    # destructured reader result. Tail transfers enter their own plans.
    def operators(form):
        if not isinstance(form, list) or not form:
            return
        operator, *args = form
        if isinstance(operator, str):
            if operator in ("quote", "lit"):
                return
            yield operator
        else:
            yield from operators(operator)
        for part in args:
            yield from operators(part)

    deps = {name: set(operators(body)) - tail_regions.get(name, set())
            for name, _, body in definitions}
    affected = {"list", "append", "cons", "reduce"}
    while True:
        more = {name for name, uses in deps.items() if uses & affected} - affected
        if not more:
            return affected
        affected.update(more)


def render_definitions(definitions):
    global literal_count
    out, table = lower_optimizer_helper("bootstrap-reduce-join"), []
    optional_table = []
    reads = []

    def read_entry(routine):
        entry = f"{routine}_unary_read"
        out.extend([
            f"fn {entry}(e: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {{",
            f"    {routine}(e, args).map(|v| Some(Step::Done(v)))",
            "}", "",
        ])
        reads.append(f"    ({entry}, {routine}),")
        return entry

    out.append(f"const CANONICAL_SIMPLE_FN_SOURCE: bool = {str(canonical_simple_fn_source()).lower()};")
    out.append(f"const CANONICAL_PRS_IMAGE_SOURCES: bool = {str(canonical_prs_image_sources()).lower()};")
    out += [
        "thread_local! { static REDUCE_JOIN_FUEL: Value = list(std::iter::repeat_n(Value::Nil, 4)); }",
        "fn try_reduce_join(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {",
        "    // A peer can fill this shared conditional at a present or future revision.",
        "    #[cfg(rbel_startup_images)]",
        "    if !evaluator.private_controls_current() { return Ok(None); }",
        "    let [function, items] = args else { return Ok(None); };",
        "    if !matches!(function, Value::Primitive(Primitive::Join)) { return Ok(None); }",
        "    let fuel = REDUCE_JOIN_FUEL.with(Clone::clone);",
        "    match bootstrap_reduce_join(evaluator, &[items.clone(), fuel]) {",
        "        Ok(Value::Pair(result)) => Ok(Some(Step::Done(result.borrow().0.clone()))),",
        "        _ => Ok(None),",
        "    }",
        "}", "",
    ]
    repl_guards = (
        ("repl.rbel.md", "rbel/repl-text-chunk", "(reversed chunks)",
         "(if reversed (join (list (repl-reverse reversed) nil) chunks) chunks)", False),
    )
    for file, name, expected_params, expected_body, bootstrap in repl_guards:
        source = (root / "areas/rbel" / file).read_text()
        _, _, params, body = parse(iter(tokens(source[source.index(f"(def {name} "):])))
        assert syntax(params) == expected_params and syntax(body) == expected_body
        table.append("    (" + ", ".join([
            json.dumps(name), "(0, 0)", json.dumps(expected_params), json.dumps(expected_body),
            "None", str(bootstrap).lower(), "&[]", "None",
        ]) + "),")
    for name in sorted(region_helpers):
        out.extend(lower_optimizer_helper(name, "public-regions.bel"))
    for name in sorted(public_helpers):
        out.extend(lower_optimizer_helper(name, "public-optimizer.bel"))
    for (function, predicate), specialized in static_predicates.items():
        params, body = read_active_reference(function)
        parameter, *remaining = params
        specialized_body = bind_predicate(body, function, parameter, predicate, specialized)
        out.extend(Lower(specialized, remaining).render(specialized_body))
        if inspection_enabled.get():
            out.extend(Lower(specialized, remaining).inspection(specialized_body))
    # The group check covers the caller. An optional callee can still be a
    # foreign or edited graph. Compare with finite syntax before recursively
    # inspecting its protection marks, including on reattachment.
    dispatch_params, dispatch_body = read_optimizer_helper("applylit", "bootstrap-dispatch.bel")
    apply_params, apply_body = read_active_reference("applyf")
    builtin_params, builtin_body = read_active_reference("applylit")
    assert syntax(dispatch_params) == syntax(apply_params) == syntax(builtin_params) == "(f args a s r m)"
    out.extend([
        "fn canonical_builtin_dispatch(e: &Evaluator) -> bool {",
        '    let Some(Value::Closure(closure)) = e.globals.get("rbel/builtin-applylit") else { return false; };',
        '    let Ok(expected) = crate::Reader::new(' + json.dumps(syntax(builtin_body), ensure_ascii=False)
        + ').read_one() else { return false; };',
        '    let Ok(parameters) = crate::Reader::new("(f args a s r m)").read_one() else { return false; };',
        "    same_syntax(&expected, &closure.body) && same_syntax(&parameters, &closure.parameters)",
        "        && protected_closure_source(closure)",
        "        && closure.lexical.local_pair.iter().all(Option::is_none) && closure.lexical.other_locals.is_empty()",
        "}",
    ])
    for name, params, body, code, condition in [
        ("applyf", apply_params, apply_body, "try_dispatch_applyf", "None"),
        ("applylit", dispatch_params, dispatch_body, "try_dispatch_applylit", "Some(canonical_builtin_dispatch)"),
    ]:
        optional_table.append("    (" + ", ".join([
            json.dumps(name), "(6, 6)", json.dumps(syntax(params), ensure_ascii=False),
            json.dumps(syntax(body), ensure_ascii=False),
            f"Some({code})" if name != "applylit" or canonical_dispatch_source() else "None",
            "true", "&[]", condition,
        ]) + "),")
    def future_paths(form, path=""):
        if not isinstance(form, list):
            return []
        if form and form[0] == "fu":
            assert len(form) == 3 and form[1] == ["s", "r", "m"]
            return [(path + "da", path + "dda")]
        return [found for index, child in enumerate(form)
                for found in future_paths(child, path + "d" * index + "a")]

    # The pure operator evaluation is compiled as one prefix only when the
    # source dispatcher and its skipped continuations are the original group.
    out.extend([
        "fn canonical_symbol_call_prefix(e: &Evaluator) -> bool {",
        '    if !matches!(e.globals.get("rbel/fast-library"), Some(Value::Primitive(Primitive::FastLibrary))) {',
        "        return false;",
        "    }",
        "    let read = |source| crate::Reader::new(source).read_one().ok();",
        "    [",
    ])
    reference_members = [
        ("evcall", "rbel/source-evcall"), ("vref", "rbel/reference-vref"),
        ("ev", "ev"), ("mev", "mev"), ("evmark", "evmark"), ("lookup", "lookup"),
        ("inwhere", "inwhere"), ("binding", "binding"), ("literal", "literal"),
        ("variable", "variable"),
    ]
    expected_members = [(alias, *read_active_reference(name)) for name, alias in reference_members]
    expected_members.extend((name, *read_optimizer_helper(name, source)) for name, source in [
        ("vref", "bootstrap-assignment.bel"), ("rbel/public-form", "bootstrap-io.bel"),
    ])
    for name, params, body in expected_members:
        out.append("        (" + ", ".join(json.dumps(x, ensure_ascii=False)
                   for x in (name, syntax(params), syntax(body))) + "),")
    out.extend([
        "    ].iter().all(|(name, params, body)| {",
        "        let Some(Value::Closure(closure)) = e.globals.get(*name) else { return false; };",
        "        closure.lexical.local_pair.iter().all(Option::is_none)",
        "            && closure.lexical.other_locals.is_empty()",
        "            && read(params).is_some_and(|source| same_syntax(&source, &closure.parameters))",
        "            && read(body).is_some_and(|source| same_syntax(&source, &closure.body))",
        "            && protected_closure_source(closure)",
        "    })",
        "}",
    ])
    params, body = read_optimizer_helper("evcall", "bootstrap-io.bel")
    optional_table.append("    (" + ", ".join([
        '"evcall"', "(5, 5)", json.dumps(syntax(params)), json.dumps(syntax(body)),
        "Some(try_symbol_call_prefix)", "true", "&[]", "Some(canonical_symbol_call_prefix)",
    ]) + "),")
    dispatch_helpers = (
        "rbel/expand-sequence-tail", "rbel/expansion-reverse", "rbel/copy-expansion-spine",
        "rbel/expand-sequence", "rbel/expand-bindings", "rbel/expand-canonical-macro",
    )
    optimizer_helpers.update(dispatch_helpers)
    region_globals.update(
        "rbel/canonical-" + name for name in ("let", "with", "withs", "and", "or", "do", "vmark")
    )
    wrappers = (root / "areas/rbel/bootstrap-io.bel").read_text()
    declarations = [parse(iter(tokens(wrappers[match.start():])))
                    for match in re.finditer(r"(?m)^\(def applym(?=\s)", wrappers)]
    _sequence, _function, (_, _, parameters, macro_dispatch) = declarations
    out.extend([
        "fn canonical_macro_dispatch_source(e: &Evaluator) -> bool {",
        '    if !matches!(e.globals.get("rbel/fast-library"), Some(Value::Primitive(Primitive::FastLibrary))) {',
        "        return false;",
        "    }",
        "    let read = |source| crate::Reader::new(source).read_one().ok();",
        "    [",
    ])
    sources = [(name, *read_optimizer_helper(name, "bootstrap-io.bel")) for name in dispatch_helpers]
    for name, params, body in sources:
        out.append("        (" + ", ".join(json.dumps(x, ensure_ascii=False)
                   for x in (name, syntax(params), syntax(body))) + "),")
    out.extend([
        "    ].iter().all(|(name, params, body)| {",
        "        let Some(Value::Closure(closure)) = e.globals.get(*name) else { return false; };",
        "        closure.lexical.local_pair.iter().all(Option::is_none)",
        "            && closure.lexical.other_locals.is_empty()",
        "            && read(params).is_some_and(|source| same_syntax(&source, &closure.parameters))",
        "            && read(body).is_some_and(|source| same_syntax(&source, &closure.body))",
        "            && protected_closure_source(closure)",
        "    })",
        "}",
    ])
    for name in dispatch_helpers:
        out.extend(lower_optimizer_helper(name, "bootstrap-io.bel"))
    out.extend(lower_canonical_binding())
    optional_table.append("    (" + ", ".join([
        '"applym"', "(6, 6)", json.dumps(syntax(parameters)), json.dumps(syntax(macro_dispatch)),
        "Some(try_canonical_macro_dispatch)", "true", "&[]", "Some(canonical_macro_dispatch_source)",
    ]) + "),")
    out.extend([
        "fn canonical_plain_closure_binding_source(e: &Evaluator) -> bool {",
        "    let read = |source| crate::Reader::new(source).read_one().ok();",
        "    [",
    ])
    for name in ("pass", "destructure", "typecheck", "literal", "variable", "mev", "ev", "evmark"):
        params, body = read_active_reference(name)
        out.append("        (" + ", ".join(json.dumps(x, ensure_ascii=False)
                   for x in (name, syntax(params), syntax(body))) + "),")
    out.extend([
        "    ].iter().all(|(name, params, body)| {",
        "        let Some(Value::Closure(closure)) = e.globals.get(*name) else { return false; };",
        "        closure.lexical.local_pair.iter().all(Option::is_none)",
        "            && closure.lexical.other_locals.is_empty()",
        "            && read(params).is_some_and(|source| same_syntax(&source, &closure.parameters))",
        "            && read(body).is_some_and(|source| same_syntax(&source, &closure.body))",
        "            && protected_closure_source(closure)",
        "    })",
        "}",
    ])
    for name, arity, handler, frame in (
        ("applyclo", 7, "try_plain_closure_binding", "CLOSURE_BODY"),
        ("destructure", 6, None, "BIND_TAIL"),
        ("pass", 6, "try_compiled_pass", None),
    ):
        params, body = read_active_reference(name)
        refs = "&[]"
        if frame:
            # Both paths finish by resuming the last source future.
            formals, resume = future_paths(body)[-1]
            slot = literal_count
            literal_count += 2
            out.append(f"const {frame}_FUTURE: usize = {slot};")
            refs = f"&[({slot}, {json.dumps(formals)}), ({slot + 1}, {json.dumps(resume)})]"
        optional_table.append("    (" + ", ".join([
            json.dumps(name), f"({arity}, {arity})", json.dumps(syntax(params)), json.dumps(syntax(body)),
            f"Some({handler})" if handler else "None", "true", refs, "Some(canonical_plain_closure_binding_source)",
        ]) + "),")
    operator_parameters, operator_source = read_active_reference("evcall")
    ((operator_formals, operator_body),) = future_paths(operator_source)
    operator_slot = literal_count
    literal_count += 2
    out.extend([
        f"const OPERATOR_FUTURE_PARAMS: usize = {operator_slot};",
        f"const OPERATOR_FUTURE_BODY: usize = {operator_slot + 1};",
    ])
    refs = f"&[({operator_slot}, {json.dumps(operator_formals)}), ({operator_slot + 1}, {json.dumps(operator_body)})]"
    optional_table.append("    (" + ", ".join([
        '"rbel/source-evcall"', "(5, 5)", json.dumps(syntax(operator_parameters)),
        json.dumps(syntax(operator_source)), "None", "true", refs, "None",
    ]) + "),")

    assignment = (root / "areas/rbel/bootstrap-assignment.bel").read_text()
    matcher = re.search(r"(?m)^\(form rbel/source-body(?=\s)", assignment)
    assert matcher
    form, source_name, source_parameters, source_body = parse(iter(tokens(assignment[matcher.start():])))
    assert (form, source_name) == ("form", "rbel/source-body")
    out.extend([
        "fn canonical_source_body(e: &Evaluator) -> bool {",
        '    let Some(forms) = e.globals.get("forms") else { return false; };',
        '    let Some(entry) = live_association(&symbol("rbel/source-body"), forms.clone()) else { return false; };',
        "    let Ok(Value::Closure(handler)) = pair_field(&entry, false) else { return false; };",
        '    let Some(mark) = e.globals.get("rbel/source-mark") else { return false; };',
        '    let Some(smark) = e.globals.get("smark") else { return false; };',
        "    if identical(mark, smark) || !matches!(fixed_fields(mark), Some([Value::Nil]))",
        "        || !matches!(fixed_fields(smark), Some([Value::Nil]))",
        "        || !protected_syntax(mark) || !protected_syntax(smark) {",
        "        return false;",
        "    }",
        "    let read = |source| crate::Reader::new(source).read_one().ok();",
        "    handler.lexical.local_pair.iter().all(Option::is_none)",
        "        && handler.lexical.other_locals.is_empty()",
        "        && read(" + json.dumps(syntax(source_parameters)) + ").is_some_and(|expected| same_syntax(&expected, &handler.parameters))",
        "        && read(" + json.dumps(syntax(source_body)) + ").is_some_and(|expected| same_syntax(&expected, &handler.body))",
        "        && protected_closure_source(&handler)",
        "}",
    ])
    args, source = read_optimizer_helper("rbel/source-frame", "bootstrap-assignment.bel")
    optional_table.append("    (" + ", ".join([
        '"rbel/source-frame"', "(2, 2)", json.dumps(syntax(args)), json.dumps(syntax(source)),
        "Some(try_source_frame)", "true", "&[]", "Some(canonical_source_body)",
    ]) + "),")
    out.extend([
        "fn canonical_variable_access_source(e: &Evaluator) -> bool {",
        "    let read = |source| crate::Reader::new(source).read_one().ok();",
        "    [",
    ])
    for original, bound in [
        ("vref", "rbel/reference-vref"), ("inwhere", "inwhere"),
        ("lookup", "lookup"), ("mev", "mev"),
    ]:
        params, body = read_active_reference(original)
        out.append("        (" + ", ".join(json.dumps(x, ensure_ascii=False)
                   for x in (bound, syntax(params), syntax(body))) + "),")
    out.extend([
        "    ].iter().all(|(name, params, body)| {",
        "        let Some(Value::Closure(closure)) = e.globals.get(*name) else { return false; };",
        "        closure.lexical.local_pair.iter().all(Option::is_none)",
        "            && closure.lexical.other_locals.is_empty()",
        "            && read(params).is_some_and(|source| same_syntax(&source, &closure.parameters))",
        "            && read(body).is_some_and(|source| same_syntax(&source, &closure.body))",
        "            && protected_closure_source(closure)",
        "    })",
        "}",
    ])
    variable_parameters, variable_body = read_optimizer_helper("vref", "bootstrap-assignment.bel")
    optional_table.append("    (" + ", ".join([
        '"vref"', "(5, 5)", json.dumps(syntax(variable_parameters)), json.dumps(syntax(variable_body)),
        "Some(try_variable_access)", "true", "&[]", "Some(canonical_variable_access_source)",
    ]) + "),")
    # Certify the existing source-aware function constructor and its
    # canonical branch. The predicate leaves other operator paths intact.
    wrappers = (root / "areas/rbel/bootstrap-io.bel").read_text()
    constructors = [parse(iter(tokens(wrappers[match.start():])))
                    for match in re.finditer(r"(?m)^\(def applym(?=\s)", wrappers)]
    _, original_fn, current_dispatch = constructors
    def read_form_handler(file, name):
        source = (root / "areas/rbel" / file).read_text()
        match = re.search(r"(?m)^\(form " + name + r"(?=\s)", source)
        assert match
        _, _, parameters, body = parse(iter(tokens(source[match.start():])))
        return parameters, body
    out.extend([
        "#[cfg(rbel_startup_images)]",
        "pub(in crate::eval) fn canonical_immediate_public_function(e: &Evaluator) -> bool {",
        "    let read = |source| crate::Reader::new(source).read_one().ok();",
        "    [",
    ])
    # The image seal installs some plans after the initial table walk.
    # Include their source dependencies in the same mutation watch without
    # installing code until each plan passes its original image checks.
    def watch_handler(name, params, body):
        optional_table.append("    (" + ", ".join([
            json.dumps(name), f"({len(params)}, {len(params)})",
            json.dumps(syntax(params)), json.dumps(syntax(body)),
            "None", "true", "&[]", "None",
        ]) + "),")
    for name, (params, body) in [
        ("rbel/reference-canonical-applym", original_fn[2:]),
        ("applym", current_dispatch[2:]),
        ("rbel/source-fn-handler", read_form_handler("bootstrap-assignment.bel", "fn")),
        ("rbel/reference-fn-form", read_form_handler("bootstrap-library.bel", "fn")),
    ]:
        if name != "applym":
            watch_handler(name, params, body)
        out.append("        (" + ", ".join(json.dumps(x, ensure_ascii=False)
                   for x in (name, syntax(params), syntax(body))) + "),")
    out.extend([
        "    ].iter().all(|(name, params, body)| {",
        "        let Some(Value::Closure(closure)) = e.globals.get(*name) else { return false; };",
        "        closure.lexical.local_pair.iter().all(Option::is_none)",
        "            && closure.lexical.other_locals.is_empty()",
        "            && read(params).is_some_and(|source| same_syntax(&source, &closure.parameters))",
        "            && read(body).is_some_and(|source| same_syntax(&source, &closure.body))",
        "            && protected_closure_source(closure)",
        "    })",
        "}",
    ])
    out.extend([
        "fn canonical_call_source_adapter(e: &Evaluator) -> bool {",
        "    let read = |source| crate::Reader::new(source).read_one().ok();",
        "    [",
    ])
    for name in ("rbel/source-call", "rbel/stack-source", "rbel/source-frame"):
        params, body = read_optimizer_helper(name, "bootstrap-assignment.bel")
        if name != "rbel/source-frame":
            watch_handler(name, params, body)
        out.append("        (" + ", ".join(json.dumps(x, ensure_ascii=False)
                   for x in (name, syntax(params), syntax(body))) + "),")
    out.extend([
        "    ].iter().all(|(name, params, body)| {",
        "        let Some(Value::Closure(closure)) = e.globals.get(*name) else { return false; };",
        "        closure.lexical.local_pair.iter().all(Option::is_none)",
        "            && closure.lexical.other_locals.is_empty()",
        "            && read(params).is_some_and(|source| same_syntax(&source, &closure.parameters))",
        "            && read(body).is_some_and(|source| same_syntax(&source, &closure.body))",
        "            && protected_closure_source(closure)",
        "    })",
        "}",
    ])
    branch_matches = [
        name[match.start():]
        for name in re.findall(r"^\x60\x60\x60rbel code runtime\n(.*?)^\x60\x60\x60$", (root / "areas/rbel/bel.rbel.md").read_text(), re.M | re.S)
        if (match := re.search(r"(?m)^\(form if(?=\s)", name))
    ]
    assert len(branch_matches) == 1
    _, _, branch_params, branch_body = parse(iter(tokens(branch_matches[0])))
    ((branch_future_params, branch_future_body),) = future_paths(branch_body)
    start_slot = literal_count
    literal_count += 2
    out.extend([
        "#[cfg(rbel_startup_images)]",
        f"const BRANCH_FUTURE_PARAMETERS: usize = {start_slot};",
        "#[cfg(rbel_startup_images)]",
        f"const BRANCH_FUTURE_BODY: usize = {start_slot + 1};",
        "#[cfg(rbel_startup_images)]",
        f"const BRANCH_FUTURE_PARAMETERS_PATH: &str = {json.dumps(branch_future_params)};",
        "#[cfg(rbel_startup_images)]",
        f"const BRANCH_FUTURE_BODY_PATH: &str = {json.dumps(branch_future_body)};",
        "#[cfg(rbel_startup_images)]",
        "fn canonical_public_branch_source(handler: &super::Closure) -> bool {",
        "    let read = |source| crate::Reader::new(source).read_one().ok();",
        "    read(" + json.dumps(syntax(branch_params)) + ").is_some_and(|value| same_syntax(&value, &handler.parameters))",
        "        && read(" + json.dumps(syntax(branch_body)) + ").is_some_and(|value| same_syntax(&value, &handler.body))",
        "}",
    ])
    resume_params, resume_body = read_active_reference("if2")
    optional_table.append("    (" + ", ".join([
        '"if2"', "(5, 5)", json.dumps(syntax(resume_params)), json.dumps(syntax(resume_body)),
        "Some(try_resume_public_branch)", "true", "&[]", "None",
    ]) + "),")
    source_params, source_body = read_optimizer_helper("evcall2", "bootstrap-assignment.bel")
    reference_params, reference_body = read_active_reference("evcall2")
    ((future_params, future_body),) = future_paths(reference_body)
    first_slot = literal_count
    literal_count += 2
    out.extend([
        f"const ARGUMENT_FUTURE_PARAMS: usize = {first_slot};",
        f"const ARGUMENT_FUTURE_BODY: usize = {first_slot + 1};",
    ])
    for name, params, body, code, refs in [
        ("evcall2", source_params, source_body, "try_call_source_adapter", "&[]"),
        ("rbel/reference-evcall2", reference_params, reference_body, "try_call_setup",
         f"&[({first_slot}, {json.dumps(future_params)}), ({first_slot + 1}, {json.dumps(future_body)})]"),
    ]:
        optional_table.append("    (" + ", ".join([
            json.dumps(name), "(5, 5)", json.dumps(syntax(params)), json.dumps(syntax(body)),
            f"Some({code})", "true", refs,
            "Some(canonical_call_source_adapter)" if name == "evcall2" else "None",
        ]) + "),")
    out.extend([
        "fn canonical_quasiquote_family(e: &Evaluator) -> bool {",
        "    let read = |source| crate::Reader::new(source).read_one().ok();",
        "    [",
    ])
    for name in ("bqthru", "bqexpair"):
        params, body = read_active_reference(name)
        out.append("        (" + ", ".join(json.dumps(x, ensure_ascii=False)
                   for x in (name, syntax(params), syntax(body))) + "),")
    out.extend([
        "    ].iter().all(|(name, params, body)| {",
        "        let Some(Value::Closure(closure)) = e.globals.get(*name) else { return false; };",
        "        closure.lexical.local_pair.iter().all(Option::is_none)",
        "            && closure.lexical.other_locals.is_empty()",
        "            && read(params).is_some_and(|source| same_syntax(&source, &closure.parameters))",
        "            && read(body).is_some_and(|source| same_syntax(&source, &closure.body))",
        "            && protected_closure_source(closure)",
        "    })",
        "}",
    ])
    params, body = read_active_reference("bqex")
    optional_table.append("    (" + ", ".join([
        '"bqex"', "(2, 2)", json.dumps(syntax(params), ensure_ascii=False), json.dumps(syntax(body), ensure_ascii=False),
        "Some(try_full_quasiquote)", "true", "&[]", "Some(canonical_quasiquote_family)",
    ]) + "),")
    predicate_loop = "None"
    for name in sorted(guarded_helpers):
        params, body = read_active_reference(name)
        if name == "rbel/region-dispatch":
            # Preserve the all-or-nothing source check for the existing dispatcher.
            lower = Lower(name, params)
            out.extend(lower.render(body))
            assert not lower.literals
            metadata = [json.dumps(name), "(3, 3)", json.dumps(syntax(params)), json.dumps(syntax(body)),
                        "Some(|e, args| if e.trusted_printer_image && e.trusted_bundled_dependencies_current() { "
                        "rbel_region_dispatch(e, args) } else { Ok(None) })",
                        "true", "&[]", "Some(canonical_private_if_and_quote)"]
            table.append("    (" + ", ".join(metadata) + "),")
            continue
        if name == "begins":
            lowered = lower_identity_prefix(params, body)
            if lowered:
                out.extend(lowered)
                metadata = [json.dumps(name), "(3, 3)", json.dumps(syntax(params)), json.dumps(syntax(body)),
                            "Some(try_identity_prefix)", "true", "&[]", "Some(canonical_identity_prefix_context)"]
                optional_table.append("    (" + ", ".join(metadata) + "),")
        if name == "some" and ("no", ["x"], ["id", "x", "nil"]) in definitions:
            lowered = lower_some_no_one(params, body)
            if lowered:
                # Both the caller's branch and the captured comparison
                # must be generated from the checked source in this image.
                predicate_loop = "Some((try_some_no_one, try_binary_equal))"
                out.extend(lowered)
                metadata = [json.dumps(name), "(2, 2)", json.dumps(syntax(params)), json.dumps(syntax(body)),
                            "Some(try_some_no_one)", "true", "&[]",
                            'Some(|e| canonical_private_if_and_quote(e) && matches!(e.globals.get("no"), Some(Value::Closure(no)) if protected_closure_source(no)))']
                optional_table.append("    (" + ", ".join(metadata) + "),")
        if name == "=":
            out.extend(lower_binary_equal(params, body))
        if name == "list":
            out.extend(lower_fresh_rest(params, body))
        arity = {"list": "(0, 12)", "=": "(2, 2)", "reduce": "(2, 2)"}.get(name, "(0, 0)")
        code = {
            "list": "Some(try_fresh_rest)", "=": "Some(try_binary_equal)", "reduce": "Some(try_reduce_join)",
        }.get(name, "None")
        condition = {
            "list": 'Some(|e| protected_body(e, "list") && protected_body(e, "append"))',
            "reduce": "Some(canonical_private_if)",
        }.get(name, "None")
        if code == "None" and unary_read(params, body):
            out.extend(Lower(name, params).render(body))
            arity, code = "(1, 1)", f"Some({read_entry(call_name(name))})"
        table.append("    (" + ", ".join([
            json.dumps(name), arity, json.dumps(syntax(params)),
            json.dumps(syntax(body)), code, "true", "&[]", condition,
        ]) + "),")
    out.append(f"#[cfg(rbel_startup_images)] const PRIVATE_PREDICATE: Option<(Native, Native)> = {predicate_loop};")
    out.append(f"#[cfg(rbel_startup_images)] const QUERY_LINKS: bool = {str(query_links(predicate_loop)).lower()};")
    params, body = read_active_reference("+")
    if syntax(params) == "ns" and syntax(body) == (
        "(foldr (fn (x y) (apply buildnum ((of c+ cddr) x y))) 0 ns)"
    ):
        body[2] = ["lit", "num", ["+", "nil", ["t"]], ["+", "nil", ["t"]]]
        optional_table.append('    ("+", (1, 2), ' + json.dumps(syntax(params)) + ", "
                              + json.dumps(syntax(body)) + ", Some(try_whole_add), true, &[], None),")
    tail_entries = {}
    list_callers = generated_list_callers(definitions)
    specializations = {
        "get": (lower_lookup, 2, 3),
        "repl-fold": (lower_fold, 3, 3),
        "inwhere": (lower_inwhere, 1, 1),
        "binding": (lower_binding, 2, 2),
        "lookup": (lower_live_lookup, 4, 4),
        "append": (lower_append, 0, 128),
        "host-expand-pattern-fn": (lower_host_expand_pattern_fn, 2, 2),
        "rbel/read-alphabetic-word": (lower_alphabetic_word, 3, 3),
        "rbel/reader-form": (lower_reader_form, 2, 2),
        "rbel/repl-split-lines": (lower_repl_split_lines, 2, 2),
    }
    suffixes = identity_suffix_reads(definitions)
    suffix_entries = []
    for name, params, body in definitions:
        if name in symbol_tree_scans:
            lowered = lower_symbol_tree_scan(name, params, body)
            if not lowered:
                continue
            out.extend(lowered)
            metadata = [json.dumps(name), "(2, 2)", json.dumps(syntax(params)), json.dumps(syntax(body)),
                        f"Some(try_{call_name(name)})", "true", "&[]", "Some(canonical_private_if_and_quote)"]
            optional_table.append("    (" + ", ".join(metadata) + "),")
            continue
        if name in specializations:
            lower_plan, minimum, maximum = specializations[name]
            out.extend(lower_plan(params, body))
            routine = "live_lookup" if name == "lookup" else call_name(name)
            condition = 'Some(|e| protected_body(e, "append"))' if name == "append" else "None"
            native = f"try_{routine}"
            if name in list_callers and name != "append":
                native = (f"|eval, args| {{ #[cfg(rbel_startup_images)] "
                          f"if !eval.list_controls_current() {{ return Ok(None); }} "
                          f"try_{routine}(eval, args) }}")
            table.append("    (" + ", ".join([
                json.dumps(name), f"({minimum}, {maximum})", json.dumps(syntax(params)),
                json.dumps(syntax(body)), f"Some({native})",
                str(name in bootstrap_compiled).lower(), "&[]", condition,
            ]) + "),")
            continue
        lower = Lower(name, params)
        if name == "rbel/tree-seen":
            lines = lower.render(body)
            signature = "fn rbel_tree_seen(evaluator: &mut Evaluator, args: &[Value]) -> Result<Value> {"
            assert lines.count(signature) == 1
            position = lines.index(signature)
            lines[position] = signature.replace("rbel_tree_seen", "rbel_tree_seen_reference")
            out.extend([
                signature,
                "    if let Some(result) = evaluator.printer_tree_seen(&args[0], &args[1]) {",
                "        return Ok(Value::truth(result));",
                "    }",
                "    rbel_tree_seen_reference(evaluator, args)",
                "}", "",
            ])
            out.extend(lines)
            table.append("    (" + ", ".join([
                json.dumps(name), "(2, 2)", json.dumps(syntax(params)), json.dumps(syntax(body)),
                "Some(|eval, args| rbel_tree_seen(eval, args).map(|value| Some(Step::Done(value))))",
                "true", "&[]", "None",
            ]) + "),")
            continue
        if name != "rbel/evaluate-form":
            out.extend(lower.render(body))
        if inspection_enabled.get() and name in borrowed_tests:
            out.extend(Lower(name, params).inspection(body))
        if name in predicate_helpers:
            out.extend(lower.render(body, predicate=True))
        if name in reader_results:
            out.extend(lower.render(body, destructured=True))
        if name == "rbel/repl-word-span":
            out.extend(lower_symbol_span(params, body))
        refs = ", ".join(f"({slot}, {json.dumps(lower.paths[key])})" for key, slot in lower.literals.items())
        routine = "rbel_constant_result" if name == "rbel/evaluate-form" else call_name(name)
        wrap = f"|eval, args| {routine}(eval, args).map(|value| Some(Step::Done(value)))"
        if name in tail_regions:
            wrap = routine
        elif name != "rbel/evaluate-form" and lower.rest is None and unary_read(params, body):
            wrap = read_entry(routine)
        if name == "rbel/evaluate-form":
            wrap = f"|eval, args| {routine}(eval, args).map(|value| (!matches!(value, Value::Nil)).then_some(Step::Done(value)))"
        arities = f"(0, {bounded_rest[name]})" if lower.rest is not None else f"({len(params)}, {len(params)})"
        # The image let shortcut and its ordinary transformer both omit
        # a static quote. Leave the shared expansion to the VM after a
        # foreign fill, including through aliases of the transformer.
        if name in list_callers or name == "bootstrap-expand-let":
            guard = "private_controls_current" if name == "bootstrap-expand-let" else "list_controls_current"
            if name in tail_regions:
                result = f"{routine}(eval, args)"
            else:
                result = wrap.removeprefix("|eval, args| ")
            wrap = (f"|eval, args| {{ #[cfg(rbel_startup_images)] "
                    f"if !eval.{guard}() {{ return Ok(None); }} "
                    f"{result} }}")
        if name in tail_regions:
            # Handoffs must recognize the installed entry, including its
            # shared-list guard, rather than the routine behind that entry.
            if name in list_callers:
                entry = f"guarded_{routine}"
                body_code = wrap.removeprefix("|eval, args| ")
                out.append(f"fn {entry}(eval: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {body_code}")
                wrap = entry
            tail_entries[name] = wrap
        if name in suffixes:
            suffix_entries.append(f"({json.dumps(name)}, {len(table)}, SuffixRead::{suffixes[name]})")
        metadata = [json.dumps(name), arities, json.dumps(syntax(params), ensure_ascii=False),
                    json.dumps(syntax(body), ensure_ascii=False), f"Some({wrap})", str(name in bootstrap_compiled).lower(), f"&[{refs}]", "None"]
        table.append("    (" + ", ".join(metadata) + "),")
    out.append("#[cfg(rbel_startup_images)] const SUFFIX_READS: &[(&str, usize, SuffixRead)] = &["
               + ", ".join(suffix_entries) + "];")
    out.extend(lower_handoffs(definitions, branch_body, tail_entries))
    macro_table = []
    for name, (file, generated, condition) in ordinary_macro_sources.items():
        source = (root / "areas/rbel" / file).read_text()
        signature = r"(?m)^\(mac " + re.escape(name) + r"(?=\s)"
        match, = re.finditer(signature, source)
        operator, authored_name, params, body = parse(iter(tokens(source[match.start():])))
        assert (operator, authored_name) == ("mac", name)
        lower = Lower(generated, params, closure_tail=True)
        out.extend(lower.render(body))
        refs = ", ".join(f"({slot}, {json.dumps(lower.paths[key])})" for key, slot in lower.literals.items())
        routine = call_name(generated)
        result = f"{routine}(eval, args)"
        if generated not in tail_regions:
            result += ".map(|value| Some(Step::Done(value)))"
        wrapper = (f"|eval, args| {{ if !eval.trusted_bundled_dependencies_current() {{ return Ok(None); }} "
                   f"#[cfg(rbel_startup_images)] if !eval.private_controls_current() {{ return Ok(None); }} "
                   f"{result} }}")
        metadata = [json.dumps(name), f"(0, {bounded_rest[generated]})",
                    json.dumps(syntax(params)), json.dumps(syntax(body)), f"Some({wrapper})",
                    "true", f"&[{refs}]", f"Some({condition})"]
        macro_table.append("    (" + ", ".join(metadata) + "),")
    symbols = ", ".join(f"super::symbol({json.dumps(name)})" for name in symbol_indices)
    storage = [f"thread_local! {{ static CONSTANTS: [Value; {len(symbol_indices)}] = [{symbols}]; }}",
               "fn constant(index: usize) -> Value { CONSTANTS.with(|values| values[index].clone()) }"]
    _, libraries = read_optimizer_helper("public-plan-library-specs", "public-optimizer.bel")
    assert libraries[0] == "list"
    dependencies = set()
    for constructor, name, functions, primitives in libraries[1:]:
        assert constructor == functions[0] == primitives[0] == "list" and name in functions
        assert all(dep.startswith("'") for dep in functions[1:])
        dependencies.update(dep[1:] for dep in functions[1:])
    assert dependencies <= bootstrap_compiled | guarded_helpers
    names = ", ".join(json.dumps(name) for name in sorted(dependencies))
    public = [
        "const PUBLIC_PLAN: Option<PublicLowerer> = Some(public_plan_root);",
        "const PUBLIC_REGION: Option<PublicLowerer> = Some(public_region_root);",
        f"const PUBLIC_LIBRARY: &[&str] = &[{names}];",
        "const PRIVATE_READS: &[(Native, PublicLowerer)] = &[",
        *reads, "];",
    ]
    planner_tests = [
        "#[cfg(test)]",
        "const PLANNER_DECLINE_TEST_HELPERS: &[(&str, PublicLowerer)] = &[",
        *[f"    ({json.dumps(name)}, {call_name(name)})," for name in
          ("public-plan-cell", "public-region-contains", "public-region-fresh")],
        "];",
    ]
    return "\n".join(storage + [f"const LITERALS: usize = {literal_count};"] + public +
                     out + planner_tests + ["const NATIVE: &[Entry] = &[", *table, "];",
                                             "const OPTIONAL_NATIVE: &[Entry] = &[", *optional_table, "];",
                                             "const MACRO_NATIVE: &[Entry] = &[", *macro_table, "];", ""])

if __name__ == "__main__":
    output = Path(sys.argv[1])
    try:
        text = render()
    except (AssertionError, IndexError, KeyError, StopIteration, ValueError):
        text = ("const CANONICAL_PRS_IMAGE_SOURCES: bool = false;\nconst CANONICAL_SIMPLE_FN_SOURCE: bool = false;\nconst LITERALS: usize = 0;\nconst NATIVE: &[Entry] = &[];\nconst OPTIONAL_NATIVE: &[Entry] = &[];\nconst MACRO_NATIVE: &[Entry] = &[];\n#[cfg(test)] const PLANNER_DECLINE_TEST_HELPERS: &[(&str, PublicLowerer)] = &[];\n"
                "#[cfg(rbel_startup_images)] const HANDOFF: Option<handoff::Entries> = None;\n"
                "#[cfg(rbel_startup_images)] const SUFFIX_READS: &[(&str, usize, SuffixRead)] = &[];\n"
                "const PUBLIC_PLAN: Option<PublicLowerer> = None;\n"
                "const PUBLIC_REGION: Option<PublicLowerer> = None;\n"
                "const PUBLIC_LIBRARY: &[&str] = &[];\n"
                "const PRIVATE_READS: &[(Native, PublicLowerer)] = &[];\n")
        text += "#[cfg(rbel_startup_images)] const PRIVATE_PREDICATE: Option<(Native, Native)> = None;\n"
        text += "#[cfg(rbel_startup_images)] const QUERY_LINKS: bool = false;\n"
    output.write_text(text, encoding="utf-8")
