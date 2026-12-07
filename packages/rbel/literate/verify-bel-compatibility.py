#!/usr/bin/env python3
"""Measure compiled rbel against the unchanged source and examples in bel.rbel.md."""
import argparse
from collections import deque
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import re
import select
import subprocess
import sys
import tempfile
import time
from threading import Lock

from check import published_fragment, published_fragments

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "implementation/native/wasm/command"))
from module_loader import extract_source, load_bundle, text
from bel_guide_sessions import guide_example_rows, transcript_chapter

# These guide prompts have independent inputs and a single expected result.
# Read both expression and expected answer from the chapter. A changed or missing
# case is an error. Session transcripts that require prior REPL state are outside
# this corpus and are counted separately.
CASES = {
    "def no": ["(quote a)", "'a", "(id 'a 'a)", "(id 'a 'b)", "(id '(a b) '(a b))",
               "(join 'a 'b)", "(join 'a)", "(id (join 'a 'b) (join 'a 'b))",
               "(car '(a . b))", "(car '(a b))", "(car nil)", "(cdr '(a . b))", "(cdr '(a b))",
               "(type 'a)", "(type '(a))", r"(type \a)", '(sym "foo")', "(nom 'foo)",
               "(lit a)", "car", "(apply join '(a b))", "(apply join 'a '(b))", "(join)",
               "(no nil)", "(no 'a)"],
    "def atom": [r"(atom \a)", "(atom nil)", "(atom 'a)", "(atom '(a))"],
    "def all": ["(all atom '(a b))", "(all atom nil)", "(all atom '(a (b c) d))", "(all atom 'a)"],
    "def some": ["(some atom '((a b) (c d)))", "(some atom '((a b) c (d e)))"],
    "def reduce": ["(reduce join '(a b c))"],
    "def cons": ["(cons 'a '(b c))", "(cons 'a 'b 'c '(d e f))"],
    "def append": ["(append '(a b c) '(d e f))", "(append '(a) nil '(b c) '(d e f))"],
    "def snoc": ["(snoc '(a b c) 'd 'e)"],
    "def list": ["(list)", "(list 'a)", "(list 'a 'b)"],
    "def map": ["(map car '((a b) (c d) (e f)))", "(map cons '(a b c) '(1 2 3))",
                "(map cons '(a b c) '(1 2))"],
    "mac fn": ["((lit clo ((x . a)) (y) (cons x y)) 'b)", "((fn (x (o y)) y) 'a)",
               "((fn (x (o y 'b)) y) 'a)", "((fn (x (o y x)) y) 'a)", "((fn (x y) x) 'a)",
               "((fn ((x y)) x) 'a)"],
    "mac or": ["(or 'a (prn 'hello))", "(apply or '(nil nil))", "(apply or '(nil a b))"],
    "def =": ["(= '(a b) '(a b))"],
    "def proper": ["(proper nil)", "(proper '(a . b))", "(proper '(a b))"],
    "def string": ['(string "foo")'],
    "def mem": ["(mem 'b '(a b c))", "(mem 'e '(a b c))", r'(mem \a "foobar")'],
    "def rev": ['(rev "able")'],
    "def drop": ["(drop 2 '(a b c d e))"],
    "def begins": ["(begins '(a b c d e) '(a b))"],
    "def hug": ["(hug '(a b c d e))"],
    "mac safe": ["(safe (car '(a b)))", "(safe (car 'a))"],
    "def compose": ["((compose car cdr) '(a b c))", "(car:cdr '(a b c))",
                    "(map ~cdr '((a) (a b c) (a b)))"],
    "def match": ["(match '(a (b) c d) (list 'a pair 'c t))"],
    "def split": [r'(split (is \a) "frantic")'],
    "def +": ["(+ 8 5)"],
    "def /": ["(+ .05 (/ 19 20))"],
    "def len": ['(len "foo")'],
    "def pos": [r'(pos \a "ask")'],
    "set dock": ["(dock '(a b c))"],
    "def digit": [r"(digit \a)", r"(digit \a i16)"],
    "def parseno": ["(read '(\"[cons _ 'b]\"))", "'¦foo bar¦", "'for|2", "'a!b.c", "'!a", "'a:b:c", "'x|~f:g!a"],
    "def bqex": ["(bqex '(bquote (comma (comma x))) nil)"],
    "def nth": ["(nth 2 '(a b c d e))", "(2 '(a b c))"],
    "def nchar": ["(nchar 65)"],
    "def first": ["(first 2 '(a b c d e))"],
    "def cut": ['(cut "foobar" 2 4)', '(cut "foobar" 2 -1)'],
    "def flip": ["((flip -) 1 10)"],
    "def part": ["((part cons 'a) 'b)"],
    "def trap": ["((trap cons 'a) 'b)"],
    "def mod": ["(mod 17 3)"],
    "def ^w": ["(^w 2+3i 3)"],
    "def adjoin": ["(adjoin 'a '(a b c))", "(adjoin 'z '(a b c))"],
    "def dedup": ['(dedup "abracadabra")'],
    "def insert": ["(insert < 3 '(1 2 4 5))"],
    "def sort": ["(sort < '(5 1 3 2 4))", "(sort (of > len) '((a b) (c) (d e) (f)))"],
    "set best": ["(best > '(5 1 3 2 4))", "(best (of > len) '((a) (b c) (d e) (f)))"],
    "def max": ["(max 3 7 2 1)"],
    "def min": ["(min 3 7 2 1)"],
    "set odd": ["(map upon.3 (list even odd))"],
    "def prs": ["(prs 'what \\ \"he said\")"],
    "def round": ["(map round '(-2.5 -1.5 -1.4 1.4 1.5 2.5))"],
}

# Each alternative was returned by both the emitted Wasm and the Rust
# interpreter after loading PG's source. Keep the original guide assertions.
SOURCE_VALUES = {
    '(map literal (list nil "foo" car))': "((nil o apply) t t)",
    "(map ((combine and) car cdr)\n       '((a . nil) (a . b) (nil . b)))": "(nil b nil)",
    r"(digit \a i16)": '"a9876543210"',
}

DYN_PROMPT = "(dyn x 'a (do (set x 'b) x))"


def is_dyn_example(prompt, expected):
    return expected == "b" and " ".join(prompt.split()) == DYN_PROMPT


def observe_recurrence(wat, assembler, selector):
    """Execute the same guide selector with a finite observation of its recursive calls."""
    command = ["node", ROOT / "literate/verify-bel-recurrence.mjs", wat, assembler, str(selector)]
    try:
        process = subprocess.run(command, capture_output=True, text=True, timeout=30)
        if process.returncode:
            raise ValueError(process.stderr.strip() or f"observer exited {process.returncode}")
        evidence = json.loads(process.stdout)
        if isinstance(evidence, dict) and evidence.get("outcome") == "returned":
            if evidence.get("matched") is True:
                return ("run", None), evidence
            if evidence.get("matched") is False:
                return ("compare", "result differed from expected value"), evidence
        if isinstance(evidence, dict) and evidence.get("outcome") == "recurrence":
            depths = evidence.get("continuation_depths")
            if (evidence.get("function") == "append" and evidence.get("arguments") == [None, None]
                    and evidence.get("dynamic_binding") == ["x", "a"]
                    and isinstance(depths, list) and len(depths) == 8
                    and all(type(d) is int and d > 0 for d in depths)
                    and all(a < b for a, b in zip(depths, depths[1:]))):
                return ("recurrence", "Repeated (append nil nil) under the same dynamic x binding."), evidence
        raise ValueError(f"unexpected recurrence evidence: {evidence!r}")
    except subprocess.TimeoutExpired:
        return ("observer", "recurrence was not established within 30 seconds"), None
    except (OSError, ValueError) as error:
        return ("observer", str(error)), None

# These additional prompts can run independently after the source has loaded.
ADDITIONAL_PROMPTS = (("(join 'a '(b c))", '(a b c)'),
 ("((list 'lit 'clo nil '(x) '(+ x 1)) 2)", '3'),
 ("(let x 'a \n    (cons x 'b))", '(a . b)'),
 ("(let (x . y) '(a b c) \n    (list x y))", '(a (b c))'),
 ("(let (x (o (y . z) '(a . b))) '(f)\n    (list x y z))", '(f a b)'),
 ("(mem 3 '(2 4 6 8) >)", '(4 6 8)'),
 ("(iflet x nil      'foo\n           '(a b c) (car x)\n                    'bar)", 'a'),
 ("(map (fn (x)\n         (aif (cdr x) (car it)))\n       '((a) (b c) (d e f) (g)))", '(nil c e nil)'),
 ('(find [= (car _) \\a] \n        \'("pear" "apple" "grape"))', '"apple"'),
 ("(caris '(a b) 'a)", 't'),
 ("(hug '(1 2 3 4 5) +)", '(3 7 5)'),
 ("(with (x 'a \n         y 'b) \n    (cons x y))", '(a . b)'),
 ("(let x 'a\n    (with (x 'b\n           y x)\n      y))", 'a'),
 ("(keep odd '(1 2 3 4 5))", '(1 3 5)'),
 ('(rem \\a "abracadabra")', '"brcdbr"'),
 ("(rem 4 '(5 3 1 2 4) >=)", '(3 1 2)'),
 ("(snap '(a b) '(1 2 3 4 5))", '((1 2) (3 4 5))'),
 ("(udrop '(a b) '(1 2 3 4 5))", '(3 4 5)'),
 ("(map idfn '(a b c))", '(a b c)'),
 ("((is 'a) 'a)", 't'),
 ("(ccc (fn (c) \n         (dyn abort c \n           (do (abort 'a)\n               (car 'b)))))", 'a'),
 ("(ccc (fn (c) \n         (dyn err (fn (x) (c 'hello))\n           (car 'b))))", 'hello'),
 ("(eif x (car 'a)\n         'oops\n         x)", 'oops'),
 ("(eif x (car '(a b))\n         'oops\n         x)", 'a'),
 ("(onerr 'oops (car 'a))", 'oops'),
 ('(map literal (list nil "foo" car))', '(t t t)'),
 ("(map variable (list 'x (uvar) t))", '(t t nil)'),
 ("((isa 'clo) map)", 't'),
 ("(let x '(a b c)\n    (set (cadr x) 'z)\n    x)", '(a z c)'),
 ('(set \\a 5)', 'Error: unfindable'),
 ('(quote a b)', 'Error: bad-form'),
 ("(let x 'a\n    (where x))", '((x . a) d)'),
 ("(dyn x 'a\n    (do (set x 'b) \n        x))", 'b'),
 ("(3 '(a b c d))", 'c'),
 ("(let x '(a b c d)\n    (set (3 x) 'z)\n    x)", '(a b z d)'),
 ("(let x '(a b c) \n    (where (car x)))", '((a b c) a)'),
 ("((fn (f x|f) x) pair 'a)", 'Error: mistype'),
 ("(map function (list car append 'foo))", '(prim clo nil)'),
 ("(map (con 'yo) '(a b c))", '(yo yo yo)'),
 ("(2:or nil '(a b c))", 'b'),
 ("(map ((combine and) car cdr)\n       '((a . nil) (a . b) (nil . b)))", '(nil t nil)'),
 ("((cand pair cdr) '(a b))", '(b)'),
 ("((cor char pair) 'a)", 'nil'),
 ("(map (upon '(a b c)) \n       (list car cadr cdr))", '(a b (b c))'),
 ("(fuse [list 'a _] '(1 2 3))", '(a 1 a 2 a 3)'),
 ('(map [pcase _\n'
  "         no   'empty\n"
  "         atom 'atom\n"
  "              'pair]\n"
  "       '(a nil '(b c)))",
  '(atom empty pair)'),
 ('(lit num (+ (t t) (t t t)) (+ () (t)))', '2/3'),
 ('(map charn "abc")', '(97 98 99)'),
 ('(> 3/4 2/3)', 't'),
 ("(< 'apple 'apply)", 't'),
 ("((rfn foo (x) (if (no x) 0 (inc:foo:cdr x))) '(a b c))", '3'),
 ("((afn (x) (if (no x) 0 (inc:self:cdr x))) '(a b c))", '3'),
 ("(runs pint '(1 1 0 0 0 1 1 1 0))", '((1 1) (0 0 0) (1 1 1) (0))'),
 ('(tokens "the age of the essay")', '("the" "age" "of" "the" "essay")'),
 ('(dups "abracadabra")', '"abr"'),
 ("(consif (cadr '(a)) '(x y))", '(x y)'),
 ("(check (car '(1 2 3)) odd)", '1'),
 ("(check (car '(1 2 3)) even)", 'nil'),
 ("(check (car '(1 2 3)) even 2)", '2'),
 ("(let x 'a\n    (withs (x 'b\n            y x)\n      y))", 'b'),
 ('(tail [caris _ \\-] "non-nil")', '"-nil"'),
 ("(lastcdr '(a b c))", '(c)'),
 ("(last '(a b c))", 'c'),
 ("(let x '(a b c)\n    (zap cdr x)\n    x)", '(b c)'),
 ("(let x '(1 2 3)\n    (++ (car x) 10)       \n    (-- (cadr x))\n    x)", '(11 1 3)'),
 ("(let x '(a b c)\n    (push 'z x)\n    (pull 'c x)\n    x)", '(z a b)'),
 ("(let x '(7 3 0 9 2 4 1)\n    (pull 4 x >=)\n    x)", '(3 0 2 1)'),
 ('(let s \'("abc")\n    (list (peek s) (peek s)))    ', '"aa"'),
 ('(let s \'("abc")\n    (list (rdc s) (rdc s)))', '"ab"'),
 ('"foo\\"bar"', '"foo\\"bar"'),
 ('(mem \\\\ "foo\\"bar")', 'nil'),
 ("(let x '(a . b)\n    (map .x (list car cdr)))", '(a b)'),
 ("(let x '(a b c)\n    `,@x)", 'Error: comma-at-outside-list'),
 ("(let x '(b c)\n    `(a . ,@x))", 'Error: splice-multiple-cdrs'),
 ("(with (x 'a y '(b))\n    `(,x . ,@y))", '(a . b)'),
 ("(let x '(a b c)\n       `,,x)", 'Error: comma-outside-backquote'),
 ('1.5', '3/2'),
 ('"foo"', '"foo"'),
 ("(cons 'a 5)", '(a . 5)'),
 ("(append '(a b c) 5)", '(a b c . 5)'),
 ("(catch \n    (throw 'a)\n    (/ 1 0))", 'a'),
 ("(let x nil\n       (each y '(a b c)\n         (push y x))\n       x)", '(c b a)'),
 ('(map (upon 3.5) (list floor ceil))', '(3 4)'),
 ("(let x '(a b c d e)\n    (poll (pop x) is!c)\n    x)", '(d e)'),
 ("(accum a\n    (map (cand odd a) '(1 2 3 4 5)))", '(1 3 5)'),
 ("(let x '(a b c d e)\n    (drain (pop x)))", '(a b c d e)'),
 ("(let x '(a b c d e)\n    (drain (pop x) is!d))", '(a b c)'),
 ("(let x '(a b c d e)\n    (wipe 2.x 4.x)\n    x)", '(a nil c nil e)'),
 ("(let x '(a b c)  \n    (list (pop x) x))", '(a (b c))'),
 ("(let x '(a b c)\n    (pop (cdr x))\n    x)", '(a c)'),
 ("(let x '(1 2 3 4 5)\n    (clean odd x)\n    x)", '(2 4)'),
 ("(let (x y z) '(a b c)\n    (swap x y z)\n    (list x y z))", '(b c a)'),
 ("(let x '(a b c d e)\n    (swap 2.x 4.x) \n    x)", '(a d c b e)'),
 ("(let x '(a b c d e)\n    (pushnew 'a x)\n    (pushnew 'z x)\n    x)", '(z a b c d e)'),
 ('(record\n    (pr \'what)\n    (pr \\ )\n    (pr "he said"))', '"what he said"'))


def inspect_chapter(chapter, examples):
    body = transcript_chapter(chapter, examples)
    lines = body.splitlines(keepends=True)
    blocks, _ = extract_source(chapter, chapter.name, body)
    fragments = [text(data) for _, data in blocks]
    pins = json.loads((ROOT / "literate/source-pin.json").read_text())
    published = ROOT / "implementation/native/examples/bootstrap"
    reference = b"".join(p.read_bytes() for p in sorted(published.glob("*.bel")))
    source_hash = hashlib.sha256(reference).hexdigest()
    # Fence boundaries can change blank lines between definitions. Preserve
    # each complete form and allow the source header to appear as Markdown.
    form_boundary = re.compile(r"(?m)(?=^\()")
    expected_header, *expected_forms = form_boundary.split(reference.decode())
    source_header, *source_forms = form_boundary.split("".join(fragments))
    if (source_hash != pins["bootstrap"]["sha256"] or
            source_header.rstrip("\n") not in ("", expected_header.rstrip("\n")) or
            [form.rstrip("\n") for form in source_forms] !=
            [form.rstrip("\n") for form in expected_forms]):
        raise ValueError("the code blocks differ from the pinned PG source")

    # Ignore prose typography while preserving backticks in fenced Bel and REPL output.
    sections = re.split(r"(?ms)(^```[^\n]*\n.*?^```\n)", body)
    inline_code = re.compile(r"(?<![\\`])(`+)(?!`)([^\n]+?)(?<!`)\1(?!`)")
    for index in range(0, len(sections), 2):
        sections[index] = inline_code.sub(r"\2", sections[index])
    guide = re.sub(r"(?ms)^```rbel code\n.*?^```\n", "", "".join(sections))
    guide = re.sub(r"(?ms)^```text\n(.*?)^```\n", r"\1", guide)
    guide = re.sub(r"(?m)^#{1,3} ", "", guide)
    guide = guide.replace("The Bel Language in rbel", "The Bel Language   12 Oct 2019", 1)
    guide = guide.replace("Bel in Bel. 9 October 2019, 9:14 GMT (by Paul Graham)\n", "", 1)
    guide_hash = hashlib.sha256(" ".join(guide.split()).encode()).hexdigest()
    if guide_hash != pins["guide"]["normalized_sha256"]:
        raise ValueError("the prose or REPL transcripts differ from the pinned PG guide")
    # In the pinned source every top-level form starts at column one. Each
    # milestone ends at a complete form inside a code fence.
    forms = []
    for (line_chars, _), fragment in zip(blocks, fragments):
        start = int(text(line_chars))
        block_lines = fragment.splitlines(keepends=True)
        starts = [i for i, line in enumerate(block_lines) if line.startswith("(")]
        for i, end in zip(starts, starts[1:] + [len(block_lines)]):
            label = block_lines[i].strip().split("(", 1)[1].split()[:2]
            forms.append((" ".join(label).rstrip(")"), start + end - 1))
    prompt_count = 0
    transcripts = {}
    for block in re.finditer(r"(?ms)^```text\n(.*?)^```$", body):
        prompts = list(re.finditer(r"(?m)^> (.*)$", block[1]))
        prompt_count += len(prompts)
        for prompt, end in zip(prompts, [p.start() for p in prompts[1:]] + [len(block[1])]):
            expression = prompt[1].strip()
            expected = block[1][prompt.end():end].strip()
            transcripts.setdefault(expression, []).append(expected)
    cases = []
    for label, expressions in CASES.items():
        index = next((i for i, (name, _) in enumerate(forms, 1) if name == label), None)
        if index is None:
            raise ValueError(f"missing source declaration {label}")
        for expression in expressions:
            matches = transcripts.get(expression, [])
            if len(set(matches)) != 1 or not matches[0] or "\n" in matches[0]:
                raise ValueError(f"expected one unambiguous guide result for {expression}")
            cases.append((index, expression, matches[0]))
    return lines, forms, cases, prompt_count, source_hash


def invoke(command):
    try:
        completed = subprocess.run([str(arg) for arg in command], capture_output=True,
                                   check=True, text=True, timeout=900)
        return completed.stdout
    except subprocess.CalledProcessError as error:
        raise ValueError(error.stderr.strip() or f"exit {error.returncode}") from error
    except subprocess.TimeoutExpired as error:
        raise ValueError("timed out after 900 seconds") from error


def published_evaluator(compiler, chapter, work):
    # Both ordinary importers use the exact chapter under test.
    (work / "bel.rbel.md").write_bytes(chapter.read_bytes())
    tools = compiler.parent.parent / "libexec/rbel"
    modules = []
    try:
        for entry in ("bel-evaluator.rbel", "bel-eval-text.rbel"):
            source = work / entry
            source.write_bytes((ROOT / "literate" / entry).read_bytes())
            wat, wasm = source.with_suffix(".wat"), source.with_suffix(".wasm")
            invoke([compiler, "emit", source, "-o", wat])
            invoke([tools / "wat2wasm", wat, "-o", wasm])
            modules.append(wasm)
        results = json.loads(invoke(["node", ROOT / "literate/verify-bel-evaluator.mjs", *modules]))
        return {"passed": True, "modules": {m.name: hashlib.sha256(m.read_bytes()).hexdigest()
                                            for m in modules}, **results}
    except (OSError, ValueError) as error:
        return {"passed": False, "diagnostic": str(error)}


def run(compiler, chapter, work, hint, jobs, publish, corpus, examples):
    from bel_guide_sessions import guide_error_check
    lines, forms, cases, total_prompts, source_hash = inspect_chapter(chapter, examples)
    if corpus != "core":
        from bel_guide_sessions import guide_prompts, prompt_location
        prompts = guide_prompts("".join(lines).splitlines())
        for reference in ADDITIONAL_PROMPTS:
            prompt_location(prompts, reference)
        extra = [(len(forms), *reference[:2]) for reference in ADDITIONAL_PROMPTS]
        cases = extra if corpus == "additional" else cases + extra
    tools = compiler.parent.parent / "libexec/rbel"
    wat, wasm, request = work / "program.wat", work / "program.wasm", work / "request.json"
    result = {"chapter": str(chapter), "source_sha256": source_hash, "forms": len(forms),
              "chapter_sha256": hashlib.sha256(chapter.read_bytes()).hexdigest(),
              "compiler": str(compiler), "guide_prompts": total_prompts, "selected": len(cases)}

    result["corpus"] = corpus
    result["compiler_wasm_sha256"] = hashlib.sha256((tools / "core.wasm").read_bytes()).hexdigest()

    def query(payload, mode="value", binary=None):
        request.write_text(json.dumps(payload, ensure_ascii=False))
        output = invoke(["node", tools / "module-query.mjs", binary or tools / "core.wasm", request, mode])
        return output if mode == "wat" else json.loads(output)

    def attempt(operation):
        try:
            operation()
        except (OSError, ValueError) as error:
            return str(error)
        return "passed"

    def emit(path):
        invoke([compiler, "emit", path, "-o", wat])

    def assemble():
        invoke([tools / "wat2wasm", wat, "-o", wasm])

    def initialize():
        # PG's first definition is no. Calling it forces every top-level
        # initializer in the emitted program before evaluating (no nil).
        value = query(None, binary=wasm)
        if value != "t":
            raise ValueError(f"(no nil) returned {value!r}, expected t")

    result["full_read"] = attempt(lambda: invoke([compiler, "read", chapter]))
    print("Full read:", result["full_read"], flush=True)
    result["full_emit"] = attempt(lambda: emit(chapter))
    print("Full emit:", result["full_emit"], flush=True)
    result["full_assemble"] = attempt(assemble) if result["full_emit"] == "passed" else "not attempted"
    print("Full assembly:", result["full_assemble"], flush=True)
    if result["full_assemble"] == "passed":
        result["full_program_wasm_sha256"] = hashlib.sha256(wasm.read_bytes()).hexdigest()
    result["full_run"] = attempt(initialize) if result["full_assemble"] == "passed" else "not attempted"
    print("Full initialization and (no nil):", result["full_run"], flush=True)

    def prefix(n):
        return "".join(lines[:forms[n-1][1]]) + "```\n"

    prefix_path = work / "prefix.rbel.md"
    def probe(n):
        prefix_path.write_text(prefix(n))
        for phase, operation in [("emit", lambda: emit(prefix_path)), ("assemble", assemble),
                                 ("initialize", initialize)]:
            diagnostic = attempt(operation)
            if diagnostic != "passed":
                print(f"Prefix {n} failed to {phase}: {diagnostic}", flush=True)
                return {"forms": n, "last": forms[n-1][0], "phase": phase, "diagnostic": diagnostic}
        print(f"Prefix {n} initialized and returned t", flush=True)
        return None

    passed = len(forms)
    if result["full_run"] != "passed":
        # Top-level initialization proceeds in source order. Bisect cumulative
        # prefixes and actually execute both sides of the final boundary.
        passed, upper = 0, len(forms)
        next_failure = next({"forms": upper, "last": forms[-1][0], "phase": phase, "diagnostic": result[key]}
                            for key, phase in [("full_emit", "emit"), ("full_assemble", "assemble"),
                                               ("full_run", "initialize")] if result[key] != "passed")
        first_hint = hint
        while upper - passed > 1:
            n = hint if hint and passed < hint < upper else (passed + upper) // 2
            failure = probe(n)
            if failure:
                upper, next_failure = n, failure
            else:
                passed = n
            hint = (n - 1 if failure else n + 1) if n == first_hint else None
        result["next_prefix"] = next_failure
    result["passing_prefix"] = {"forms": passed, "last": forms[passed-1][0] if passed else None}
    print("Passing source prefix:", passed, "of", len(forms), result["passing_prefix"]["last"], flush=True)

    ready = [(expr, expected) for n, expr, expected in cases if n <= passed]
    definitions = prefix(passed) if passed else ""
    results, timings, observations = {}, {}, {}
    result.update(example_modules=[], comparisons=[], status="running", jobs=jobs)
    lock = Lock()
    def record(case, outcome, seconds, observation=None):
        expr, expected = case
        phase, diagnostic = outcome
        with lock:
            results[case] = outcome
            timings[case] = round(seconds, 2)
            row = {"prompt": expr, "expected": expected, "phase": phase,
                   "matched": diagnostic is None, "seconds": timings[case]}
            if observation is not None:
                observations[case] = observation
                row["observation"] = observation
            if diagnostic is not None:
                row["diagnostic"] = diagnostic
            if len(results) % 10 == 0:
                print(f"Checked {len(results)} expected values", flush=True)
            result["comparisons"].append(row)
            publish(result)

    publish(result)
    def check(group):
        if not group:
            return
        parts = [definitions]
        for i, (expr, expected) in enumerate(group):
            if expected.startswith("Error:"):
                expr, expected = guide_error_check(expr, expected)
            parts.append(f"\n```rbel example=guide-{i}\n{expr}\n=>\n{expected}\n```\n")
        path = work / "examples.rbel.md"
        path.write_text("".join(parts))
        print(f"Compiling one module for {len(group)} comparisons", flush=True)
        try:
            bundle = load_bundle([path], query)
            compiler_hash = hashlib.sha256((tools / "core.wasm").read_bytes()).hexdigest()
            wat.write_text(query(["check-bundle", bundle], "wat"))
            assemble()
            result["example_modules"].append({"comparisons": len(group), "compiler_wasm_sha256": compiler_hash,
                                              "module_sha256": hashlib.sha256(wasm.read_bytes()).hexdigest()})
        except (OSError, ValueError) as error:
            print(f"Could not compile {len(group)} comparisons: {error}", flush=True)
            if len(group) > 1:
                midpoint = len(group) // 2
                check(group[:midpoint])
                check(group[midpoint:])
            else:
                record(group[0], ("compile", str(error)), 0)
            return
        # Each independent prompt uses the compiler's normal example selector.
        # Keep the initialized module across selectors and collect all mismatches.
        print(f"Executing {len(group)} comparisons", flush=True)
        pending = deque()
        for index, case in enumerate(group):
            if is_dyn_example(*case):
                start = time.monotonic()
                outcome, evidence = observe_recurrence(wat, tools / "wat2wasm", index)
                record(case, outcome, time.monotonic() - start, evidence)
            else:
                pending.append(index)
        def next_index():
            with lock:
                return pending.popleft() if pending else None

        def worker():
            index = next_index()
            while index is not None:
                command = ["node", ROOT / "literate/verify-bel-examples.mjs", wasm, "--queue", str(len(group))]
                with tempfile.TemporaryFile(mode="w+") as errors, subprocess.Popen(
                    command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=errors, bufsize=0
                ) as process:
                    while index is not None:
                        start = time.monotonic()
                        try:
                            process.stdin.write(f"{index}\n".encode())
                        except BrokenPipeError:
                            pass  # Read the child's diagnostic below.
                        if not select.select([process.stdout], [], [], 10)[0]:
                            print(f"Running {group[index][0]}", flush=True)
                        if not select.select([process.stdout], [], [], 890)[0]:
                            process.kill()
                            line = None
                            outcome = ("runner", "example timed out after 900 seconds")
                        else:
                            line = process.stdout.readline()
                        if line:
                            diagnostic = json.loads(line)
                            outcome = ("compare", "result differed from expected value") if diagnostic is False else (
                                "run", diagnostic)
                        elif line == b"":
                            errors.seek(0)
                            details = errors.read().strip()
                            error = next((line for line in details.splitlines() if "Check failed:" in line),
                                         details[-1000:] or "example runner ended early")
                            outcome = ("runner", error)
                        record(group[index], outcome, time.monotonic() - start)
                        index = next_index()
                        if not line:
                            break  # Start a fresh Wasm instance after a crash or timeout.

        with ThreadPoolExecutor(max_workers=min(jobs, len(group))) as workers:
            tasks = [workers.submit(worker) for _ in range(min(jobs, len(group)))]
            for task in tasks:
                task.result()

    alternatives = [(expr, SOURCE_VALUES[expr]) for expr, _ in ready if expr in SOURCE_VALUES]
    check(ready + alternatives)
    failures, disagreements = independent_differences(ready, results, observations)
    executed = sum(results[key][0] in ("run", "compare", "recurrence") for key in ready)
    passed = sum(results[key] == ("run", None) for key in ready)
    result.update(attempted=len(ready), executed=executed, passed=passed, failures=failures,
                  guide_source_disagreements=disagreements, source_value_checks=len(alternatives),
                  slowest_cases=[{"prompt": expr, "seconds": timings[(expr, expected)]}
                                 for expr, expected in sorted(timings, key=timings.get, reverse=True)[:5]],
                  skipped_beyond_prefix=len(cases)-len(ready), outside_corpus=total_prompts-len(cases))
    print(f"Guide examples: {passed}/{len(ready)} matched; {executed} executed on Wasm; "
          f"{result['skipped_beyond_prefix']} selected after the passing prefix; "
          f"{result['outside_corpus']} other guide prompts outside this corpus.")
    return result


def independent_differences(cases, results, observations):
    failures, disagreements = [], []
    for expr, expected in cases:
        phase, diagnostic = results[(expr, expected)]
        if is_dyn_example(expr, expected):
            if phase == "recurrence":
                disagreements.append({"prompt": expr, "guide_value": expected, "source_outcome": "recurrence",
                                      "reason": diagnostic, "observation": observations[(expr, expected)]})
            else:
                failures.append({"prompt": expr, "expected_source_outcome": "recurrence", "phase": phase,
                                 "diagnostic": "Expected recursive append calls. " +
                                     ("Selector returned the guide value b." if diagnostic is None else diagnostic)})
        elif expr in SOURCE_VALUES:
            source_value = SOURCE_VALUES[expr]
            source_phase, source_error = results[(expr, source_value)]
            if phase == "compare" and (source_phase, source_error) == ("run", None):
                disagreements.append({"prompt": expr, "guide_value": expected, "source_value": source_value})
            else:
                failures.append({"prompt": expr, "expected": expected, "expected_source_value": source_value,
                                 "phase": phase, "source_check_phase": source_phase,
                                 "diagnostic": diagnostic or "Unexpectedly matched the guide value.",
                                 "source_check_diagnostic": source_error})
        elif diagnostic is not None:
            failures.append({"prompt": expr, "expected": expected, "phase": phase, "diagnostic": diagnostic})
    return failures, disagreements


def compatibility_summary(result):
    guide = {"matched": result["passed"], "total": result["selected"], "attempted": result["attempted"]}
    external = {"matched": 0, "total": 0, "attempted": 0}
    known, regressions = [], []
    for cohort, label in [(result, "guide"), (result.get("sessions"), "guide"),
                          (result.get("published_examples"), "published examples")]:
        if cohort is None:
            continue
        known.extend(dict(corpus=label, **item) for item in cohort.get("guide_source_disagreements", []))
        regressions.extend(dict(corpus=label, **item) for item in cohort.get("failures", []))
        if cohort is not result:
            score = guide if label == "guide" else external
            score["matched"] += cohort["passed"]
            score["attempted"] += cohort["attempted"]
            score["total"] += cohort["attempted"] + cohort["skipped"]
    for phase in ("full_read", "full_emit", "full_assemble", "full_run"):
        if result[phase] != "passed":
            regressions.append({"phase": phase, "diagnostic": result[phase]})
    evaluator = result.get("published_evaluator")
    if evaluator is not None and not evaluator["passed"]:
        regressions.append({"phase": "published evaluator", "diagnostic": evaluator["diagnostic"]})
    full_guide = result["corpus"] == "all" and "sessions" in result
    guide_count = result["guide_prompts"] if full_guide else guide["total"]
    external_count = result.get("published_examples", {}).get("prompt_count", external["total"])
    for label, score, count in (("guide", guide, guide_count), ("published examples", external, external_count)):
        if score["attempted"] != count or score["total"] != count:
            regressions.append({"phase": "coverage", "corpus": label,
                                "diagnostic": f"Selected {score['total']} and attempted {score['attempted']} of {count} prompts."})
        score["total"] = count
    return {"guide": guide, "published_examples": external,
            "transcripts": {key: guide[key] + external[key] for key in guide},
            "known_source_differences": known, "regressions": regressions,
            "source_compatible": not regressions}


def report_outcome(summary, strict_guide):
    for difference in summary["known_source_differences"]:
        source = difference.get("source_value") or difference.get("source_diagnostic") or difference["reason"]
        expr = " ".join(difference["prompt"].split())
        print(f"KNOWN  {expr}  |  guide {difference['guide_value']}  |  source {source}")
    for failure in summary["regressions"]:
        case = failure.get("prompt") or failure.get("expression") or failure["phase"]
        print(f"REGRESSION  {case}  |  {failure.get('diagnostic') or failure.get('error')}")
    score = summary["transcripts"]
    print(f"{score['matched']}/{score['total']} transcript checks matched. "
          f"Known source differences {len(summary['known_source_differences'])}. "
          f"Regressions {len(summary['regressions'])}.")
    return int(not summary["source_compatible"] or (strict_guide and bool(summary["known_source_differences"])))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("chapter", type=Path, nargs="?", default=ROOT / "literate/bel.rbel.md")
    parser.add_argument("--rbel", type=Path, default=ROOT / "target/rbel-wasm-bootstrap/bin/rbel")
    parser.add_argument("--report", type=Path, default=ROOT / "target/bel-compatibility/report.json")
    parser.add_argument("--prefix-hint", type=int, help="probe this source prefix first after full-program failure")
    parser.add_argument("--strict-guide", action="store_true", help="also fail on verified source/guide disagreements")
    parser.add_argument("--corpus", choices=("core", "additional", "all"), default="core",
                        help="which independent published examples to run")
    parser.add_argument("--jobs", type=int, choices=range(1, 9), default=3, help="concurrent independent Wasm instances")
    parser.add_argument("--sessions", action="store_true", help="also run ordered stateful guide transcripts")
    parser.add_argument("--evaluator", action="store_true", help="also test PG's own interpreter and scheduler")
    parser.add_argument("--examples-file", type=Path, help="also run PG's separate published belexamples.txt session")
    parser.add_argument("--published-examples", action="store_true", help="include PG's pinned external examples using the local cache")
    args = parser.parse_args()
    try:
        if args.published_examples and args.examples_file is None:
            from bel_guide_sessions import cached_published_examples
            args.examples_file = cached_published_examples(ROOT / "target/bel-compatibility/belexamples.txt")
        if args.examples_file:
            from bel_guide_sessions import published_session
            transcripts = published_session(args.examples_file)
            external_count = sum(line.startswith(b"> ") for line in args.examples_file.read_bytes().splitlines())
    except (OSError, ValueError) as error:
        parser.error(str(error))
    args.report.parent.mkdir(parents=True, exist_ok=True)
    def publish(data):
        with tempfile.NamedTemporaryFile(mode="w", dir=args.report.parent, delete=False) as output:
            json.dump(data, output, indent=2)
            output.write("\n")
        os.replace(output.name, args.report)

    with tempfile.TemporaryDirectory(prefix="rbel-compatibility-") as directory:
        compiler, chapter, work = args.rbel.resolve(), args.chapter.resolve(), Path(directory)
        tools = compiler.parent.parent / "libexec/rbel"
        request = work / "guide-request.json"

        def query_guide(value):
            request.write_text(json.dumps(value, ensure_ascii=False))
            return json.loads(invoke(["node", tools / "module-query.mjs", tools / "core.wasm", request]))

        examples = guide_example_rows(chapter, query_guide)
        result = run(compiler, chapter, work, args.prefix_hint, args.jobs, publish, args.corpus, examples)
        publish(result)
        if args.evaluator:
            result["published_evaluator"] = (published_evaluator(compiler, chapter, work)
                if result["full_run"] == "passed" else {"passed": False, "diagnostic": "source did not initialize"})
            publish(result)
        if args.sessions:
            from bel_guide_sessions import session_steps, run_sessions
            sessions = session_steps(chapter, examples)
            prompt_count = sum(not step[3] for steps in sessions.values() for step in steps)
            result["selected_with_sessions"] = result["selected"] + prompt_count
            result["outside_selected_corpora"] = result["guide_prompts"] - result["selected_with_sessions"]
            if result["full_run"] == "passed":
                result["sessions"] = run_sessions(compiler, chapter, work, transcripts=sessions)
            else:
                result["sessions"] = {"attempted": 0, "passed": 0, "failures": [],
                                      "skipped": prompt_count,
                                      "reason": "full source did not initialize"}
            publish(result)
        if args.examples_file:
            from bel_guide_sessions import run_sessions
            result["published_examples"] = (run_sessions(compiler, chapter, work / "examples-file",
                transcripts=transcripts) if result["full_run"] == "passed" else
                {"attempted": 0, "passed": 0, "skipped": sum(map(len, transcripts.values())),
                 "reason": "full source did not initialize"})
            pins = json.loads((ROOT / "literate/source-pin.json").read_text())
            result["published_examples"]["source_file_sha256"] = pins["examples"]["sha256"]
            result["published_examples"]["prompt_count"] = external_count
    result["summary"] = compatibility_summary(result)
    result["status"] = "complete"
    publish(result)
    print("Report:", args.report)
    return report_outcome(result["summary"], args.strict_guide)


if __name__ == "__main__":
    sys.exit(main())
