"""Ordered REPL sessions from the checked-in PG guide.

Each session starts with the loaded source and gets its own mutable globals.
The first line identifies a prompt; the runner reads its complete expression
and answer from the chapter. The point template and its comparison function
are introduced by two ordinary guide code blocks with no printed answer.
The saved continuation is invoked after its creating expression has returned,
then invoked again with a different value.
"""

import re


def guide_example_rows(chapter, query):
    from module_loader import extract_source, read_example_blocks, text

    _, fences = extract_source(chapter, chapter.name, chapter.read_text())
    return [(int(text(line)), int(text(block)), name, text(expr), text(expected) if expected else None, mode)
            for line, block, name, expr, expected, mode in read_example_blocks(chapter.name, fences, query)]


def transcript_chapter(chapter, examples):
    """Recover the original prose and REPL transcripts from the literate guide."""
    fence = re.compile(r"^```(text|rbel example(?:=[a-z][a-z0-9-]*)?)\n(.*?)^```\n", re.M | re.S)
    blocks = {}
    for _, block, _, expression, expected, _ in examples:
        prompt = '> ' + expression + '\n'
        if expected is not None:
            prompt += expected + '\n'
        blocks.setdefault(block, []).append(prompt)

    def transcript(group):
        # Adjacent fences are steps from one transcript. For a display example
        # the following text fence contains the guide's original printed answer.
        parts = []
        for block in fence.finditer(group[0]):
            body = block[2]
            if block[1] == 'text':
                parts.append(body)
                continue
            line = source.count('\n', 0, group.start() + block.start()) + 2
            parts.extend(blocks[line])
        return '```text\n' + ''.join(parts) + '```\n'

    source = chapter.read_bytes().decode('utf-8')
    return re.sub('(?:' + fence.pattern + ')+', transcript, source, flags=fence.flags)


# The executable sessions are declared by repeated example names in the guide.
NAMED_SESSIONS = ('association-lists', 'saved-continuation')

# Match the published prompt and answer. An optional zero-based occurrence
# distinguishes identical transcripts that appear more than once.
SESSIONS = {
    'shared-list-mutation': [
        ("(set x '(a b c) y x)", '(a b c)'),
        ("(set (cadr x) 'z)", 'z'),
        ('y', '(a z c)', 0),
        ("(push 'hello x)", '(hello a z c)'),
        ('x', '(hello a z c)'),
        ('y', '(a z c)', 1),
        ("(set x '((a)) y x)", '((a))'),
        ('y', '((a))'),
        ("(push 'hello (car x))", '(hello a)'),
        ('y', '((hello a))'),
    ],
    'queue': [
        ('(set x (newq))', '(nil)'),
        ("(enq 'a x)", '((a))'),
        ("(enq 'b x)", '((a b))'),
        ('(deq x)', 'a'),
        ('x', '((b))'),
    ],
    'array': [
        ("(set a (array '(2 3) 0))", '(lit arr (lit arr 0 0 0) (lit arr 0 0 0))'),
        ('(a 1 1)', '0'),
        ('(a 1)', '(lit arr 0 0 0)'),
        ('(++ (a 1 1) 5)', '5'),
        ('a', '(lit arr (lit arr 5 0 0) (lit arr 0 0 0))'),
        ('(swap (a 1) (a 2))', '(lit arr 5 0 0)'),
        ('a', '(lit arr (lit arr 0 0 0) (lit arr 5 0 0))'),
    ],
    'table': [
        ("(set k (table '((a . b) (c . d))))", '(lit tab (a . b) (c . d))'),
        ("(k 'a)", 'b'),
        ("(k 'z)", 'nil'),
        ("(map k '(a c))", '(b d)'),
        ('(set k!a 1 k!z 2)', '2'),
        ('k', '(lit tab (z . 2) (a . 1) (c . d))'),
        ("(tabrem k 'z)", '((a . 1) (c . d))'),
        ('k', '(lit tab (a . 1) (c . d))'),
    ],
    'point-template': [
        ('(set p (make point))', '(lit tab (x . 0) (y . 0))'),
        ('(set q (make point x 1 y 5))', '(lit tab (x . 1) (y . 5))'),
        ('p!x', '0'),
        ('(++ p!x)', '1'),
        ('(swap p!x p!y)', '1'),
        ('p', '(lit tab (x . 0) (y . 1))'),
        ('(above q p (make point))', 't'),
    ],
    'backquote': [
        ("(set x 'a)", 'a'),
        ('`(x ,x y)', '(x a y)'),
        ('`(x ,x y ,(+ 1 2))', '(x a y 3)'),
        ("(set y '(c d))", '(c d)'),
        ('`(a b ,@y e f)', '(a b c d e f)'),
    ],
    'guide-backquote-expander': [
        ("(bqex1 '(x y z))", '((quote (x y z)) nil)'),
        ("(bqex1 '(comma x))", '(x t)'),
        ("(bqex1 '(comma-at x))", '((splice x) t)'),
    ],
    'repeated-prompts': [
        ("'a", 'a', 1),
        ('(quote a)', 'a', 1),
        ("(join 'a 'b)", '(a . b)', 1),
        ("(id '(a b) '(a b))", 'nil', 1),
        ("(list 'a 'b)", '(a b)'),
        ("(2 '(a b c))", 'b', 1),
    ],
    'shared-reader-input': [
        ("(set x '(a #1=(b) #1 c))", '(a #1=(b) #1 c)'),
        ('(id (2 x) (3 x))', 't'),
    ],
    'random-digits': [
        ('(nof 10 (rand 10))', '(9 7 6 2 9 1 7 0 0 0)'),
    ],
    'file-read': [
        ('(from "foo"  \n    (drain (read)))', '(a b c)'),
        ('(from "foo"\n    (readall))', '(a b c)'),
    ],
    'file-load': [
        ('(to "example.bel"    \n    (print \'(def foo (x) (cons \'a x))))', 'nil'),
        ('(load "example.bel")', 'nil'),
        ("(foo 'b)", '(a . b)'),
    ],
    'guide-functions-and-macros': [
        ("(nilwith 'a)", '(nil . a)'),
        ("((fn- (x y) (cons x y)) 'a 'b)", '(a . b)'),
        ("(foo 'a)", '((x . a))'),
        ("(foo 'b)", '((x . b))'),
        ('(bar 3)', '5'),
        ("(block 'e1 'e2 'e3)", '((fn x ((fn x e3) e2)) e1)'),
        ("(sname '+)", 'plus'),
        ("(dyn snerg 'a \n    (foo))", 'a'),
        ("(consa 'z)", 'Error: mistype'),
        ("(foo '(b b))", 'Error: mistype'),
        ('(foo)  ', 'a'),
    ],
    'macro-assignment': [
        ("((macro (v) `(set ,v 'a)) x)", 'a'),
        ('x', 'a', 2),
    ],
    'wait': [
        ("(set x '(nil nil a b c))", '(nil nil a b c)'),
        ('(wait (fn () (pop x)))', 'a'),
        ('x', '(b c)'),
    ],
    'pair-fields': [
        ('x', '(a . b)'),
        ("(xar x 'c)", 'c'),
        ('x', '(c . b)', 0),
        ('x', '(c . b)', 1),
        ("(xdr x 'd)", 'd'),
        ('x', '(c . d)'),
    ],
    'initial-variable': [
        ('a', '10'),
    ],
    'cdr-location': [
        ('(where (cdr x))', '((a b c) d)'),
    ],
    'dynamic-scope': [
        ('x', 'a', 0),
        ("(dyn x 'z (join x 'b))", '(z . b)'),
        ('x', 'a', 1),
    ],
}

# These prompts write output that must be checked along with the return value.
PRINTED_RESULTS = {
    'shared-sublist': ("(let x '(a) \n    (list x x))", '(#1=(a) #1)'),
    'shared-list': ("(let x '(a b c)\n    (list x x))", '(#1=(a b c) #1)'),
    'shared-cdr': ("(let x '(a b c)\n    (cons x x))", '(#1=(a b c) . #1)'),
    'prn': ('(with (x "foo" y \'bar)\n    (prn \'x x \'y y))', 'x "foo" y bar \nbar'),
    'whilet': ("(let x '(a b c)\n    (whilet y (pop x)\n      (pr y))\n    x)", 'abcnil'),
    'loop': ('(loop x 1 (+ x 1) (< x 5) \n    (pr x))', '1234nil'),
    'while': ("(let x '(a b c)\n    (while (pop x)\n      (pr x)))", '(b c)(c)nilnil'),
    'til': ("(let x '(a b c d e)  \n    (til y (pop x) (= y 'c)\n      (pr y))\n    x)", 'ab(d e)'),
    'for': ('(for x 1 10 \n    (pr x))', '12345678910nil'),
    'repeat': ("(repeat 3 \n    (pr 'bang))", 'bangbangbangnil'),
}
SESSIONS.update({name: [prompt] for name, prompt in PRINTED_RESULTS.items()})

# pr treats nil as the empty string. Only the REPL's final print emits "nil".
PRINTED_SOURCE_VALUES = {"while": "(b c)(c)nil"}
SYMBOL_PREDICATE_CASE = ("((fn (f x|f) (cons x 'b)) sym 'a)", "(a . b)")

# PG's guide specifies when each expression fails. Match the corresponding
# rbel error value so a missing definition or an unrelated failure cannot pass.
def guide_error_check(expression, expected):
    errors = {
        "Error: can't call car on a non-nil atom.": "type-error",
        "Error: unfindable": "unsupported-place",
        "Error: bad-form": "invalid-unary-form",
        "Error: mistype": "parameter-type",
        "Error: underargs": "missing-or-improper-arguments",
        "Error: atom-arg": "missing-or-improper-arguments",
        "Error: comma-at-outside-list": "comma-at-outside-list",
        "Error: splice-multiple-cdrs": "splice-multiple-cdrs",
        "Error: comma-outside-backquote": "comma-outside-backquote",
    }
    return f"(try (do {expression} nil) (catch problem problem))", errors[expected]


def source_error_disagreement(expression, expected, diagnostic):
    # bc-run reports a failed task after its error handlers have unwound.
    if ((expression, expected) == SYMBOL_PREDICATE_CASE and isinstance(diagnostic, str)
            and re.search(r': (?:mx-prim|bc-run): "type-error" \(form starts here; site [0-9]+\)\Z', diagnostic)):
        return {'prompt': expression, 'guide_value': expected, 'source_diagnostic': 'type-error',
                'reason': 'The predicate calls sym on the symbol a. PG defines sym on lists of characters.'}
    return None


def compare_session_result(name, expr, expected, outcome, compare_printed_source):
    """Classify a Wasm selector result. A null outcome matched its transcript."""
    if (expr, expected) == SYMBOL_PREDICATE_CASE:
        if outcome is None:
            return 'source-error', f'Matched transcript {expected}. PG’s source raises type-error.'
        difference = source_error_disagreement(expr, expected, outcome)
        if difference:
            return 'known-difference', difference
    if name in PRINTED_SOURCE_VALUES and (expr, expected) == PRINTED_RESULTS[name][:2]:
        source_value = PRINTED_SOURCE_VALUES[name]
        if outcome is None:
            return 'source-value', f'Matched transcript {expected!r}. PG’s source prints {source_value!r}.'
        if outcome is False:
            alternate = compare_printed_source(name)
            if alternate is None:
                return 'known-difference', {
                    'prompt': expr, 'guide_value': expected, 'source_value': source_value,
                    'reason': 'pr prints nil as an empty string. The REPL prints the final nil.'}
            if alternate is False:
                return 'source-value', f'Output differed from both the transcript and PG’s source value {source_value!r}.'
            return 'source-value', alternate
    return 'run', 'result differed from the guide' if outcome is False else outcome


SETUP_FORMS = {
    'file-read': [
        (
            '(to "foo" \n'
            "  (map prn '(a b c)))"
        ),
    ],
    'point-template': [
        '(tem point x 0 y 0)',
        '(set above (of > !y))',
    ],
    'guide-backquote-expander': [
        (
            '(def bqex1 (e)\n'
            '  (if (no e)   (list nil nil)\n'
            "      (atom e) (list (list 'quote e) nil)\n"
            '               (case (car e)\n'
            '                 comma    (list (cadr e) t)\n'
            "                 comma-at (list (list 'splice (cadr e)) t)\n"
            '                          (bqexpair1 e))))'
        ),
        (
            '(def bqexpair1 (e)\n'
            '  (with ((a achange) (bqex1 (car e))\n'
            '         (d dchange) (bqex1 (cdr e)))\n'
            '    (if (or achange dchange)\n'
            "        (list (if (caris d 'splice)\n"
            "                  (if (caris a 'splice)\n"
            '                      `(apply append (spa ,(cadr a)) (spd ,(cadr d)))\n'
            '                      `(apply cons ,a (spd ,(cadr d))))\n'
            "                  (caris a 'splice)\n"
            '                  `(append (spa ,(cadr a)) ,d)\n'
            '                  `(cons ,a ,d))\n'
            '              t)\n'
            "        (list (list 'quote e) nil))))"
        ),
    ],
    'guide-functions-and-macros': [
        (
            '(mac nilwith (x)\n'
            "  (list 'cons nil x))"
        ),
        (
            '(mac fn- (parms expr)\n'
            '  `(lit clo nil ,parms ,expr))'
        ),
        (
            '(def foo (x)\n'
            '  scope)'
        ),
        (
            '(def bar (x)\n'
            "  ((list 'lit 'clo scope '(y) '(+ x y)) 2))"
        ),
        (
            '(def block args\n'
            '  (reduce (fn (x y)\n'
            "            (list (list 'fn 'x y) x))\n"
            '          args))'
        ),
        (
            '(def sname (s)\n'
            '  (case s \n'
            "    + 'plus\n"
            "    - 'minus\n"
            "      'unknown))"
        ),
        (
            '(def foo ()\n'
            '  snerg)'
        ),
        (
            '(def consa ((t xs pair)) \n'
            "  (cons 'a xs))"
        ),
        (
            "(def foo ((o (t (x . y) [caris _ 'a]) '(a . b)))\n"
            '  x)'
        ),
    ],
}

# These short transcripts start with a value specified in the guide's prose.
INITIAL_BINDINGS = {
    "pair-fields": "(set x '(a . b))", "initial-variable": "(set a 10)",
    "cdr-location": "(set x '(a b c))", "dynamic-scope": "(set x 'a)",
}


def guide_prompt(lines, line, output_lines=1):
    """Read a possibly multiline expression and its printed REPL answer."""
    if not lines[line - 1].startswith('> '):
        raise ValueError(f'line {line}: expected guide prompt')
    end = line
    while end < len(lines) and not lines[end].startswith(('> ', '```')):
        end += 1
    contents = [lines[line - 1][2:], *lines[line:end]]
    if len(contents) <= output_lines or not contents[-1].strip():
        raise ValueError(f'line {line}: missing expected value')
    return '\n'.join(contents[:-output_lines]), '\n'.join(contents[-output_lines:])


def guide_prompts(lines):
    """Index reconstructed REPL prompts by expression and published answer."""
    prompts = {}
    for line, source in enumerate(lines, 1):
        if source.startswith('> '):
            # The prn example shows printed output and the REPL return value.
            output_lines = 2 if source.startswith('> (with (x "foo" y \'bar)') else 1
            prompt = guide_prompt(lines, line, output_lines)
            prompts.setdefault(prompt, []).append(line)
    return prompts


def prompt_location(prompts, reference):
    matches = prompts.get(reference[:2], [])
    if len(reference) == 2 and len(matches) == 1:
        return matches[0]
    if len(reference) == 3 and reference[2] < len(matches):
        return matches[reference[2]]
    raise ValueError(f'missing or ambiguous guide prompt {reference!r}')


def session_steps(chapter, examples):
    body = transcript_chapter(chapter, examples)
    prompts = guide_prompts(body.splitlines())
    setups = {}
    for fence in re.finditer(r'(?ms)^```text\n(.*?)^```$', body):
        setups.setdefault(fence[1].removesuffix('\n'), []).append(body.count('\n', 0, fence.start()) + 2)
    sessions = {}
    for name, references in SESSIONS.items():
        steps = [(prompt_location(prompts, ref), *ref[:2], False) for ref in references]
        for source in SETUP_FORMS.get(name, []):
            matches = setups.get(source, [])
            if len(matches) != 1:
                raise ValueError(f'{chapter.name}: missing or ambiguous setup for {name}: {source!r}')
            steps.append((matches[0], source, None, True))
        if name in INITIAL_BINDINGS:
            steps.append((steps[0][0] - 1, INITIAL_BINDINGS[name], None, True))
        sessions[name] = sorted(steps)

    for name in NAMED_SESSIONS:
        steps = [(line, expr, expected, False)
                 for line, _, session, expr, expected, mode in examples if session == name and mode == 'equal']
        if not steps:
            raise ValueError(f'{chapter.name}: missing guide session {name}')
        sessions[name] = steps
    return sessions


def cached_published_examples(cache_path):
    """Fetch PG's examples once and publish the cached file after verifying its pin."""
    from pathlib import Path
    from tempfile import TemporaryDirectory
    from urllib.request import urlopen

    cache_path = Path(cache_path)
    if cache_path.is_file():
        published_session(cache_path)
        return cache_path

    url = 'https://sep.turbifycdn.com/ty/cdn/paulgraham/belexamples.txt'
    cache_path.parent.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=cache_path.parent) as directory:
        staged = Path(directory) / cache_path.name
        try:
            with urlopen(url, timeout=30) as response:
                staged.write_bytes(response.read())
        except OSError as error:
            raise ValueError(f'Could not fetch {url}: {error}. Supply PG’s file with --examples-file.') from error
        published_session(staged)
        staged.replace(cache_path)
    return cache_path


def published_session(path):
    """Read every prompt from PG's separate Bel Examples for Lisp Programmers."""
    import hashlib
    import json
    from pathlib import Path

    pin = json.loads(Path(__file__).with_name('source-pin.json').read_text())['examples']
    raw = path.read_bytes()
    if hashlib.sha256(raw).hexdigest() != pin['sha256']:
        raise ValueError(f'{path}: example session differs from the published file')
    lines = raw.decode('utf-8').splitlines()
    # Keep each group that shares mutable state in one Wasm instance. Other
    # examples can run independently, even if one reaches the execution limit.
    groups = [(14, 20), (45, 47), (49, 52), (60, 63), (64, 73), (74, 87)]
    sessions = {}
    for line, prompt in enumerate(lines, 1):
        if not prompt.startswith('> '):
            continue
        end = line
        while end < len(lines) and lines[end] and not lines[end].startswith('> '):
            end += 1
        expression = '\n'.join([prompt[2:], *lines[line:end-1]])
        start = next((start for start, last in groups if start <= line <= last), line)
        sessions.setdefault(f'example-{start}', []).append((line, expression, lines[end-1], False))
    return sessions


def run_sessions(compiler, chapter, work, names=None, transcripts=None):
    """Compile the unchanged chapter once and start a separate instance per session."""
    import concurrent.futures
    import hashlib
    import json
    from pathlib import Path
    import select
    import subprocess
    import tempfile
    import time
    from module_loader import chars, load_bundle

    work = Path(work).resolve() / 'sessions'
    work.mkdir(parents=True, exist_ok=True)
    tools = Path(compiler).parent.parent / 'libexec/rbel'
    runner = Path(__file__).with_name('verify-bel-examples.mjs')
    request = work / 'request.json'
    wasm, wat = work / 'sessions.wasm', work / 'sessions.wat'
    # Keep discovery and emission on exactly the same compiler even if another
    # build replaces the installed bundle while the transcripts run.
    core = work / 'compiler.wasm'
    compiler_bytes = (tools / 'core.wasm').read_bytes()
    compiler_hash = hashlib.sha256(compiler_bytes).hexdigest()
    core.write_bytes(compiler_bytes)

    def query(value, mode='value'):
        request.write_text(json.dumps(value, ensure_ascii=False))
        result = subprocess.run(['node', str(tools / 'module-query.mjs'), str(core),
                                 str(request), mode], text=True, capture_output=True, timeout=900)
        if result.returncode:
            raise ValueError(result.stderr.strip())
        return result.stdout if mode == 'wat' else json.loads(result.stdout)

    sessions = session_steps(chapter, guide_example_rows(chapter, query)) if transcripts is None else transcripts
    if names is not None:
        sessions = {name: sessions[name] for name in names}
    starts, source_checks = {}, {}
    try:
        bundle = load_bundle([chapter], query)
        # Each isolated session runs its own selectors against the published definitions.
        bundle[4].clear()
        for name, steps in sessions.items():
            starts[name] = len(bundle[4])
            for line, expr, expected, setup in steps:
                body = f'(do {expr} t)' if setup else expr
                if name == 'shared-reader-input':
                    # PG's reader returns a graph. A lexical macro evaluates
                    # that exact graph in the current world, preserving sharing.
                    body = f'(let parsed (read (list {json.dumps(expr)})) (record (print ((macro () parsed)))))'
                    expected = json.dumps(expected)
                elif name == 'random-digits':
                    # The published output is one possible random sequence.
                    body = f'(let digits {expr} (and (= (len digits) 10) (all [and (whole _) (< _ 10)] digits)))'
                    expected = 't'
                elif name in PRINTED_RESULTS:
                    # Record side effects and print the returned value exactly
                    # as the guide's REPL does, including pair labels.
                    body = f'(record (print {expr}))'
                    expected = '"' + expected.replace('\\', '\\\\').replace('"', '\\"') + '"'
                elif not setup and expected.startswith('Error:'):
                    body, expected = guide_error_check(expr, expected)
                bundle[4].append([bundle[1][0], chars(str(line)), f'session-{name}-{line}',
                                  chars(body), chars('t' if setup else expected)])
            if name in PRINTED_SOURCE_VALUES:
                source_checks[name] = len(bundle[4])
                bundle[4].append([bundle[1][0], chars(str(line)), f'session-{name}-source',
                                  chars(body), chars(json.dumps(PRINTED_SOURCE_VALUES[name]))])
        wat.write_text(query(['check-bundle', bundle], 'wat'))
        result = subprocess.run([str(tools / 'wat2wasm'), str(wat), '-o', str(wasm)],
                                text=True, capture_output=True, timeout=900)
        if result.returncode:
            raise ValueError(result.stderr.strip())
    except (OSError, ValueError, subprocess.TimeoutExpired) as exc:
        return {'compiler_wasm_sha256': compiler_hash, 'module_sha256': None,
                'attempted': 0, 'passed': 0, 'failures': [{'phase':'compile', 'error':str(exc)}],
                'skipped': sum(not step[3] for steps in sessions.values() for step in steps), 'sessions': {}}

    module_hash = hashlib.sha256(wasm.read_bytes()).hexdigest()

    def compare_printed_source(name):
        # The transcript check ran in its own instance. Repeat with the source answer.
        try:
            check = subprocess.run(['node', runner, wasm, str(source_checks[name]), '1'],
                                   text=True, capture_output=True, timeout=900, check=True)
            return json.loads(check.stdout)
        except (OSError, ValueError, subprocess.SubprocessError) as exc:
            return str(exc)

    def execute(item):
        name, steps = item
        result = {'attempted': 0, 'passed': 0, 'failures': [], 'skipped': 0, 'setup_checked': 0,
                  'prompt_seconds': {}}
        if name == 'random-digits':
            result['comparison'] = 'The result must be a list of ten integers from zero through nine.'
            result['random_seed'] = 0
        def checkpoint(active_line):
            temporary = work / (name + '.partial')
            temporary.write_text(json.dumps({'session': name, 'active_line': active_line,
                'compiler_wasm_sha256': compiler_hash, 'module_sha256': module_hash, **result},
                ensure_ascii=False, indent=2) + '\n')
            temporary.replace(work / (name + '.json'))

        command = ['node', str(runner), str(wasm), str(starts[name]), str(len(steps))]
        if name == 'random-digits':
            # Reproduce the rejection-sampling workload as well as its output.
            command.extend(['1', str(result['random_seed'])])
        with tempfile.TemporaryDirectory(dir=work) as session_dir, tempfile.TemporaryFile(mode='w+') as errors, subprocess.Popen(
            command, cwd=session_dir, stdout=subprocess.PIPE, stderr=errors, bufsize=0
        ) as proc:
            for index, (line, expr, expected, setup) in enumerate(steps):
                checkpoint(line)
                start = time.monotonic()
                phase = 'setup' if setup else 'run'
                raw = None
                if not select.select([proc.stdout], [], [], 900)[0]:
                    error = 'example timed out after 900 seconds'
                else:
                    raw = proc.stdout.readline()
                    if raw:
                        outcome = json.loads(raw)
                        if outcome is None:
                            result['setup_checked' if setup else 'passed'] += 1
                        if setup:
                            error = 'setup result differed from expected' if outcome is False else outcome
                        else:
                            phase, error = compare_session_result(name, expr, expected, outcome,
                                                                  compare_printed_source)
                    else:
                        errors.seek(0)
                        error = errors.read().strip() or 'example runner ended early'
                if not setup:
                    result['attempted'] += 1
                    result['prompt_seconds'][str(line)] = round(time.monotonic() - start, 2)
                if phase == 'known-difference':
                    result.setdefault('guide_source_disagreements', []).append(dict(line=line, **error))
                    continue
                if error is not None:
                    result['failures'].append({'line': line, 'expression': expr, 'expected': expected,
                                               'phase': phase, 'error': error})
                    print(f'Guide session {name}, line {line}: {error}', flush=True)
                    # Even if creating foo failed, run both published reads
                    # so their own host operation and diagnostic are recorded.
                    if not raw or (setup and name != 'file-read'):
                        proc.kill()
                        result['skipped'] = sum(not step[3] for step in steps[index+1:])
                        break
        checkpoint(None)
        print(f"Session {name}: {result['passed']}/{sum(not step[3] for step in steps)}", flush=True)
        return name, result

    # Separate processes give each transcript its own initially pristine globe.
    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
        results = dict(pool.map(execute, sessions.items()))
    return {'compiler_wasm_sha256': compiler_hash, 'module_sha256': module_hash,
            'attempted': sum(row['attempted'] for row in results.values()),
            'passed': sum(row['passed'] for row in results.values()),
            'skipped': sum(row['skipped'] for row in results.values()),
            'guide_source_disagreements': [item for row in results.values()
                                          for item in row.get('guide_source_disagreements', [])],
            'failures': [dict(failure, session=name) for name, row in results.items()
                         for failure in row['failures']], 'sessions': results}
