#!/usr/bin/env python3
"""Check real source-unit linking through both native and portable semantic frontend.

Hosts perform only source snapshots/document scanning transport/graph discovery. Namespace,
visibility, lexical renaming, and located parsing execute in modules.rbel.md.
"""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile
from module_loader import load_bundle, chars, text

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
OUTPUT = ROOT / 'target/module-verification'


def document(definitions, examples):
    return ('```rbel code\n' + definitions + '\n```\n' +
            '\n'.join(f'```rbel example={name}\n{expression}\n=>\n{expected}\n```\n'
                      for name, expression, expected in examples))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--core', type=Path, default=ROOT / 'target/rbel-core-bootstrap/core.wasm')
    parser.add_argument('--rbel', type=Path, default=ROOT / 'target/rbel-command/bin/rbel')
    parser.add_argument('--portable-rbel', type=Path,
                        default=ROOT / 'target/rbel-wasm-bootstrap/bin/rbel')
    parser.add_argument('--portable-only', action='store_true')
    parser.add_argument('--wat2wasm', type=Path, default=ROOT / 'target/bel-wasm-tools/node_modules/.bin/wat2wasm')
    args = parser.parse_args()
    OUTPUT.mkdir(parents=True, exist_ok=True)
    checks = []
    (OUTPUT / 'results.json').write_text(json.dumps({'passed': False, 'checks': []})+'\n')

    with tempfile.TemporaryDirectory(prefix='module acceptance ', dir=OUTPUT) as directory:
        work = Path(directory)
        request = work / 'request.json'
        def query(value, mode='value', binary=None, success=True, timeout=180):
            request.write_text(json.dumps(value, ensure_ascii=False))
            result = subprocess.run(['node', str(HERE / 'module-query.mjs'), str(binary or args.core), str(request), mode],
                                    text=True, capture_output=True, timeout=timeout)
            if (result.returncode == 0) != success:
                raise AssertionError((value[0] if value else value, result.returncode, result.stderr[-4000:]))
            if not success:
                return result.stderr
            return result.stdout if mode == 'wat' else json.loads(result.stdout)
        def write(name, body):
            path = work / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(body)
            return path
        def verify(label, root, timeout=180):
            bundle = load_bundle([root], query)
            wat = query(['check-bundle', bundle], 'wat')
            output = work / (label + '.wat')
            binary = output.with_suffix('.wasm')
            output.write_text(wat)
            subprocess.run([str(args.wat2wasm), str(output), '-o', str(binary)], check=True, capture_output=True)
            query([f'mod-example-{i}' for i in range(len(bundle[4]))], 'selectors', binary, timeout=timeout)
            if not args.portable_only:
                result = subprocess.run([str(args.rbel), 'check', str(root)], capture_output=True, text=True, timeout=timeout)
                if result.returncode:
                    raise AssertionError((label, result.stderr[-4000:]))
                native = work / (label + '-native.wat')
                result = subprocess.run([str(args.rbel), 'emit', str(root), '-o', str(native)], capture_output=True, text=True, timeout=timeout)
                if result.returncode:
                    raise AssertionError((label, result.stderr[-4000:]))
                if native.read_text() != query(['compile-bundle', bundle], 'wat'):
                    raise AssertionError((label, 'native/portable linked output differs'))
            checks.append(label)
            print('PASS', label, flush=True)
            return bundle

        demo = ROOT / 'literate/review-demo'
        for library in ['integers.rbel.md', 'utf8.rbel.md']:
            write(library, (demo.parent / library).read_text())
        guidance = (demo / 'review.rbel.md').read_text()
        write('review-demo/review.rbel.md', guidance)
        coworker = write('review-demo/reviewer.rbel', (demo / 'coworker.rbel').read_text())
        verify('raw-entry-imports-string', coworker)
        verify('bare-string-without-binding', write('bare-string.rbel.md',
            '```rbel string\nAn unbound text value.\n```\n'
            '```rbel code\n(def main (x) x)\n```\n'
            '```rbel example\n(main (quote ok))\n=>\nok\n```\n'))
        legacy = write('legacy-prose.rbel.md', '```rbel prose=notes\nOld spelling.\n```\n')
        try:
            load_bundle([legacy], query)
        except (ValueError, AssertionError) as error:
            if 'unsupported rbel fence' not in str(error):
                raise
        else:
            raise AssertionError('legacy prose fence accepted by portable loader')
        if not args.portable_only:
            result = subprocess.run([str(args.rbel), 'check', str(legacy)], capture_output=True, text=True)
            if result.returncode == 0 or 'unsupported rbel fence' not in result.stderr:
                raise AssertionError(('legacy-prose-native', result.returncode, result.stderr[-4000:]))
        checks.append('legacy-prose-fence-rejected')
        if not args.portable_only:
            product = work / 'review'
            original = 'Read the change and its tests.\nExplain what the author can do next.'
            edited = 'Suggest one next step.'
            subprocess.run([args.rbel, 'build', coworker, '-o', product], check=True)
            assert subprocess.check_output([product], input=b'review') == original.encode()
            write('review-demo/review.rbel.md', guidance.replace(original, edited, 1))
            stale = subprocess.run([args.rbel, 'check', coworker], capture_output=True, text=True)
            if stale.returncode == 0 or 'review-prompt-text' not in stale.stderr:
                raise AssertionError(('stale guidance expectation', stale.stderr))
            write('review-demo/review.rbel.md', guidance.replace(original, edited))
            subprocess.run([args.rbel, 'check', work / 'review-demo/review.rbel.md'], check=True)
            subprocess.run([args.rbel, 'build', coworker, '-o', product], check=True)
            if subprocess.check_output([product], input=b'review') != edited.encode():
                raise AssertionError('raw entry did not return edited guidance verbatim')
        library = """```rbel code
(export value events)
(def events () '(nil))
```
```rbel code=value
(do (xar (events) (join 'initialized (car (events)))) (join 'original nil))
```
```rbel code=private-value
nil
```
"""
        write('values.rbel.md', library)
        consumer = """```rbel code
(import "values.rbel.md" as values)
```
```rbel code=alias
values/value
```
```rbel code=nothing
nil
```
```rbel code=run
(fn (x) alias)
```
```rbel example=eager
(car (values/events))
=>
(initialized)
```
```rbel example=shared
(do (xar (run nil) 'edited) (car values/value))
=>
edited
```
```rbel example=only-once
(car (values/events))
=>
(initialized)
```
```rbel example=initialized-nil
nothing
=>
nil
```
"""
        verify('named-code-initializes-once-in-import-order', write('consumer.rbel.md', consumer))
        write('private-text.rbel.md', '```rbel string=notes\nKeep this private.\n```\n')

        for kind, declaration in [('flat', ''), ('module', '(module names)\n(export coin)\n')]:
            verify('shadow-coin-' + kind, write(kind + '-coin.rbel.md', document(
                declaration + "(def coin (x) (join 'authored x))", [
                    ('direct', "(coin '(arg))", '(authored arg)'),
                    ('apply', "(apply coin '((arg)))", '(authored arg)'),
                    ('first-class', "((fn (f) (f '(arg))) coin)", '(authored arg)'),
                    ('local', "((fn (coin) (coin '(local))) (fn (x) x))", '(local)'),
                ])))

        # A single giant Wasm function for these branches overflows some
        # engines' native branch range. Exercise every selector on one instance.
        many = [
            (f"case-{i}", f"(pick '(item-{i} b c d e f g h i j))", f"item-{i}")
            for i in range(160)
        ]
        verify('large-literate-example-dispatch', write('large.rbel.md', document(
            "(def pick (x) (car x))", many)))

        # Both branches import the same mutable library. Its initializer runs
        # once before either branch, and each file can reuse an example label.
        write('shared-world.rbel.md', document(
            """(set loads (join 'shared (try loads (catch unused nil))))
(def dependency-entry (x) 'wrong-entry)
(mac remember (x) (join 'quote (join x nil)))""", [
                ('local-label', "(remember untouched)", 'untouched'),
            ]))
        write('world-left.rbel', """(import "shared-world.rbel.md")
(set loads (join 'left loads))
""")
        write('world-right.rbel', """(import "shared-world.rbel.md")
(set loads (join 'right loads))
""")
        root = write('import-world.rbel.md', document(
            """(import "world-left.rbel")
(import "world-right.rbel")
(def main (x) (join x loads))""", [
                ('local-label', "(main (remember root))", '(root right left shared)'),
            ]))
        graph = verify('legacy-world-imports-and-diamond-order', root)
        wat = work / 'world-entry.wat'
        binary = wat.with_suffix('.wasm')
        wat.write_text(query(['compile-bundle', graph], 'wat'))
        subprocess.run([str(args.wat2wasm), str(wat), '-o', str(binary)], check=True, capture_output=True)
        if query('entry-argument', binary=binary) != ['entry-argument', 'right', 'left', 'shared']:
            raise AssertionError('legacy world did not invoke the root definition')
        forged = json.loads(json.dumps(graph))
        forged[3].append(['unit-0', chars('missing.rbel'), 'unit-1'])
        if 'edge' not in query(['compile-bundle', forged], 'wat', success=False):
            raise AssertionError('dynamic legacy graph accepted a forged edge')
        origin = json.loads(json.dumps(graph))
        bad_example = next(row for row in origin[4] if row[0] != 'unit-0')
        bad_example[3] = chars('(')
        if 'shared-world.rbel.md' not in query(['check-bundle', origin], 'wat', success=False):
            raise AssertionError('missing imported example source origin')
        checks.append('legacy-world-entry-and-source-validation')

        long_list = '(' + ' '.join(['item'] * 350) + ')'
        root = write('world.rbel.md', document("""(def main (x) x)
(def list xs xs)
(def pairp (x) (id (type x) 'pair))
(def copy-list (xs) (if xs (join (car xs) (copy-list (cdr xs))) nil))
(set dynamic-name 'global)
(mac original (x) `(quote ,x))
(set alias original)
(mac original (x) (list 'quote 'replaced))
(mac bquote (x) (list 'quote 'custom))""", [
            ('nested-argument-depth', f"(copy-list '{long_list})", long_list),
            ('operand-edits-next-form', """(let form '(join (do (xar (cdr (cdr form)) ''changed) 'first) 'old)
              ((macro () form)))""", '(first . changed)'),
            ('operand-edits-selected-closure', """(let f (fn (x y) (join x y))
              (let body (car (cdr (cdr (cdr (cdr f)))))
                (after (f 'same (do (xar body 'id) 'same)) (xar body 'join))))""", 't'),
            ('resume-second-operand-twice', """(let saved (join nil nil)
              (let calls (join nil nil)
                (let result ((fn (x y) y) (xar calls (join 'first (car calls)))
                              (ccc (fn (k) (do (xar saved k) 'start))))
                  (if (id result 'start) ((car saved) 'again)
                      (id result 'again) ((car saved) 'done)
                      (join result (car calls))))))""", '(done first)'),
            ('macro-alias-redefinition', "(list (original first) (alias second) `third)", '(replaced second custom)'),
            ('macro-lexical-shadow', "(let alias (fn (x) x) (alias 'shadow))", 'shadow'),
            ('dynamic-bind-and-restore', "(list (dyn dynamic-name 'inner dynamic-name) dynamic-name)", '(inner global)'),
            ('live-binding-priority', """(let dynamic-name 'lexical
              (list dynamic-name (dyn dynamic-name 'inner dynamic-name) dynamic-name))""",
             '(lexical inner lexical)'),
            ('install-after-cached-miss', """(let before (try new-binding (catch e 'absent))
              (do (set new-binding 'installed) (list before new-binding)))""", '(absent installed)'),
            ('character-number-boundary', r'(list (char-code \A) (code-char 233))', r'(65 \é)'),
            ('large-unary-literal', '(code-char 9731)', r'\☃'),
            ('reject-noninteger-character', "(try (code-char 1/2) (catch e e))", 'invalid-unicode'),
            ('dotted-value-assignment', "(set harmless '(lit . tail))", '(lit . tail)'),
            ('escape-through-handler', """(do (set cleaned nil)
              (list (ccc (fn (exit) (after (try (exit 'escaped) (catch e 'caught))
                                    (set cleaned 'clean)))) cleaned))""", '(escaped clean)'),
            ('validate-dynamic-catch', "(try (try (err 'boom) (oops e e)) (catch e e))", 'invalid-try'),
            ('removing-primitive-binding', """(let cell (car (where car))
              (do (xar cell 'removed-car)
                  (let result (try car (catch e 'gone)) (do (xar cell 'car) result))))""", 'gone'),
            ('catch-normal-error', "(try (err 'message) (catch e e))", 'message'),
            ('location-through-closure', """(let pair (join 'a 'b)
              (do (set ((fn (x) (car x)) pair) 'new) pair))""", '(new . b)'),
            ('globe-renamed-cell', """(do (set old-name 'value)
              (let cell (car (where old-name))
                (do old-name (xar cell 'renamed) (list (try old-name (catch e 'gone)) renamed))))""", '(gone value)'),
            ('optional-and-dotted-pattern', """((fn ((a . rest) (o value a)) (list a rest value))
              '(head . tail))""", '(head tail head)'),
            ('typed-rest', "((fn args|pairp args) 'a 'b)", '(a b)'),
            ('bad-typed-pattern', "(try ((fn ((t x)) x) 'x) (catch e e))", 'invalid-typed-parameter'),
            ('bad-optional-pattern', "(try ((fn ((o x nil extra)) x)) (catch e e))", 'invalid-parameter-spec'),
            ('literal-parameter', "(try ((fn (apply) t) 'anything) (catch e e))", 'literal-parameter'),
        ]))
        verify('runtime-world-macros-control-and-locations', root)
        resumable = ROOT / 'literate/resumable-control.rbel.md'
        verify('resumable-control-and-threads', resumable)
        portable = subprocess.run([str(args.portable_rbel), 'check', str(resumable)],
                                  capture_output=True, text=True, timeout=180)
        if portable.returncode or 'checked 38 examples' not in portable.stderr:
            raise AssertionError(('resumable-control-portable-session', portable.stderr[-4000:]))
        # This chapter imports all of PG's source and runs his evaluator inside Wasm.
        verify('published-library-optimizations', ROOT / 'literate/bel-optimization-checks.rbel.md', timeout=900)
        # A saved continuation may outlive a failed invocation and its peers.
        # Only the waiting thread retains payload when the parent aborts.
        root = write('abandoned-peer.rbel', """(def run (action)
  (if (id action 'abort)
      (dyn lock t
        (do (set ran nil)
            (let owned payload (thread (do (id owned 'unused) (set ran t))))
            (set payload nil)
            (let answer (ccc (fn (k) (set saved k) nil)) nil)
            (err 'aborted)))
      (id action 'saved) (if ran nil (if saved t nil))
      (set payload (car action))))
""")
        wat = write('abandoned-peer.wat', query(['compile-bundle', load_bundle([root], query)], 'wat'))
        binary = wat.with_suffix('.wasm')
        subprocess.run([str(args.wat2wasm), str(wat), '-o', str(binary)], check=True)
        subprocess.run(['node', str(HERE / 'verify-control-collection.mjs'), str(binary)], check=True)
        checks.append('abandoned-peer-collection')
        root = write('streams.rbel.md', document("""(def run (request)
  (if (id request 'open) (ops "input" 'in)
      (id request 'copy)
        (let dst (ops "copy" 'out)
          (after (let src (ops "input" 'in)
                   (after (copy-bits src dst) (cls src)))
                 (cls dst)))
      (id request 'stdio) (copy-bits nil nil)
      (id request 'read-only) (try (wrb \\1 (ops "input" 'in)) (catch e e))
      (id request 'wrong-bit) (try (wrb \\x nil) (catch e e))
      (id request 'missing) (try (ops "absent" 'in) (catch e e))
      (id request 'fabricated) (try (stat '(stream . out)) (catch e e))
      (id (car request) 'type) (type (cdr request))
      (id (car request) 'inspect) (try (car (cdr request)) (catch e e))
      (id (car request) 'close) (cls (cdr request))
      (id (car request) 'status) (stat (cdr request))
      (rdb (cdr request))))
(def copy-bits (src dst)
  (let bit (rdb src)
    (if (id bit 'eof) 'done (do (wrb bit dst) (copy-bits src dst)))))
""", [
            ('write-bit', r"""(let s (ops "example" 'out) (after (wrb \1 s) (cls s)))""", r'\1'),
            ('read-bit', """(let s (ops "example" 'in) (after (rdb s) (cls s)))""", r'\1'),
        ]))
        bundle = verify('file-streams-across-calls', root)
        wat = write('streams.wat', query(['compile-bundle', bundle], 'wat'))
        binary = wat.with_suffix('.wasm')
        subprocess.run([str(args.wat2wasm), str(wat), '-o', str(binary)], check=True)
        subprocess.run(['node', str(HERE / 'verify-file-streams.mjs'), str(binary), str(work)], check=True)
        checks.append('file-streams-and-host-contents')
        # Keep these as separate programs so each feature must select its own
        # execution path without a top-level assignment or imported bootstrap.
        standalone = [
            ('stream-helper-shadow', "(def stream-state (x) x)\n(def stream-wrap (x) (stream-state x))",
             "(stream-wrap 'user)", 'user'),
            ('example-expression', "(def f () 'ordinary)", "((macro (form) form) 'yes)", 'yes'),
            ('destructuring', '(def first ((x y)) x)', "(first '(a b))", 'a'),
            ('optional', "(def f ((o x 'default)) x)", '(f)', 'default'),
            ('scope', '(def f (x) (car (car scope)))', "(f 'arg)", 'x'),
            ('globe', '(def f () (id globe (cdr (car globe))))', '(f)', 't'),
            ('macro-value', '(def f (x) ((macro (raw) raw) x))', "(f 'yes)", 'yes'),
            ('generated-dyn', "(mac with-name (x) `(dyn name ,x name))\n(def main (x) (with-name x))",
             "(main 'works)", 'works'),
            ('generated-example', "(mac with-name (x) `(dyn name ,x name))\n(def main (x) x)",
             "(with-name 'works)", 'works'),
            ('applied-named-macro', "(mac first (x y) x)\n(def main (args) (apply first args))",
             "(main '(a b))", 'a'),
            ('passed-named-macro', "(mac first (x y) x)\n(def main (args) (invoke first args))\n"
             "(def invoke (f args) (apply f args))", "(main '(a b))", 'a'),
            ('named-macro-example', "(mac first (x y) x)\n(def main (x) x)",
             "(join (id first first) (apply first '(a b)))", '(t . a)'),
            ('literal-closure', '(def f (x) ((lit clo nil (value) value) x))', "(f 'yes)", 'yes'),
            ('primitive-as-data', '(def f () (car (lit prim join)))', '(f)', 'lit'),
        ]
        for label, definitions, expression, expected in standalone:
            root = write(label + '.rbel.md', document(definitions, [('ordinary-call', expression, expected)]))
            bundle = verify('standalone-' + label, root)
            if label in ('generated-dyn', 'applied-named-macro', 'passed-named-macro'):
                wat = work / (label + '-entry.wat')
                binary = wat.with_suffix('.wasm')
                wat.write_text(query(['compile-bundle', bundle], 'wat'))
                subprocess.run([str(args.wat2wasm), str(wat), '-o', str(binary)], check=True)
                value = 'works' if label == 'generated-dyn' else ['a', 'b']
                if query(value, binary=binary) != expected:
                    raise AssertionError((label, 'compiled entry returned the wrong value'))

        root = write('macros.rbel.md', document("""(module macros)
(export main)
(def syntax-list xs xs)
(mac first (keep discarded) keep)
(mac delay (expr) (syntax-list 'fn nil expr))
(mac guard (test . body) `(if ,test (do ,@body) 'skipped))
(def template (x rest) `(start ,x ,@rest))
(def local-template (join car cdr rest) `(a ,@rest))
(def main (x) ((delay (first x missing))))""", [
            ('raw-operands-and-generated-closure', "(main 'captured)", 'captured'),
            ('spliced-macro-arguments', "(guard t 'discarded 'last)", 'last'),
            ('shadowed-macro-name', "(let first (fn args args) (first 'one 'two))", '(one two)'),
            ('quoted-macro-name', "'(first ignored missing)", '(first ignored missing)'),
            ('template-primitive-shadow', "(local-template 'bad 'bad 'bad '(b c))", '(a b c)'),
            ('runtime-template', "(template 'a '(b c))", '(start a b c)'),
        ]))
        verify('user-macros-and-quasiquote', root)
        write('a.rbel', '(module a)\n(export run)\n(def helper (x) (join \'a x))\n(def run (x) (helper x))\n')
        write('b.rbel', '(module b)\n(export run)\n(def helper (x) (join \'b x))\n(def run (x) (helper x))\n')
        root = write('main.rbel.md', document(
            '(import "a.rbel" as a)\n(import "b.rbel" as b)\n(def main (x) (join (a/run x) (b/run x)))', [
                ('private-helper-names', "(main '(x))", '((a x) b x)'),
                ('qualified-quote', '(id \'a/run (sym "a/run"))', 't'),
                ('alias-independent-binding', "(let a 'ignored (a/run nil))", '(a)'),
            ]))
        main_bundle = verify('private-names-and-qualified-quote', root)
        write('shared.rbel', '(module shared)\n(export identify)\n(def identify (x) x)\n')
        write('left.rbel', '(module left)\n(import "shared.rbel" as shared)\n(export get)\n(def get () shared/identify)\n')
        write('right.rbel', '(module right)\n(import "shared.rbel" as shared)\n(export get)\n(def get () shared/identify)\n')
        root = write('diamond.rbel.md', document(
            '(import "left.rbel" as left)\n(import "right.rbel" as right)\n(def main () (id (left/get) (right/get)))',
            [('diamond-function-identity', '(main)', 't')]))
        verify('diamond-identity', root)
        write('flat.rbel', '(def helper (x) (join \'global x))\n')
        root = write('scope.rbel.md', document(
            '(import "flat.rbel")\n(def main (x) (helper x))', [
                ('legacy-import', '(main nil)', '(global)'),
                ('let-initializer-outer', '(let helper (helper nil) helper)', '(global)'),
                ('named-shadow-different-arity', "(let helper (fn () 'local) (helper))", 'local'),
                ('primitive-shadow-different-arity', "(let car (fn () 'shadow) (car))", 'shadow'),
                ('let-body-inner', "(let helper (fn (x) (join 'local x)) (helper nil))", '(local)'),
                ('fn-parameter-shadow', "((fn (helper) (helper nil)) (fn (x) (join 'local x)))", '(local)'),
                ('rest-binding-shadow', "((fn helper helper) 'local)", '(local)'),
                ('catch-binding-shadow', "(try (err 'raised) (catch helper helper))", 'raised'),
            ]))
        verify('legacy-and-lexical-scopes', root)
        root = write('hygiene.rbel.md', document(
            '(import "flat.rbel")\n(def main (sc-global-0 sc-global-1) (helper sc-global-1))', [
                ('parameter-hygiene', "(main 'ignored '(ok))", '(global ok)'),
                ('let-global-name-hygiene', "(let sc-global-1 'poison (helper nil))", '(global)'),
                ('parameter-global-name-hygiene', "((fn (sc-global-1) (helper nil)) 'poison)", '(global)'),
                ('catch-global-name-hygiene', "(try (err 'poison) (catch sc-global-1 (helper nil)))", '(global)'),
                ('nested-generated-names', "(let sc-local-0 'outer ((fn (sc-global-1) (helper (join sc-local-0 nil))) 'poison))", '(global outer)'),
                ('catch-scope-hygiene', "(let sc-local-0 'outer (join (try (err 'inner) (catch sc-local-0 sc-local-0)) (join sc-local-0 nil)))", '(inner outer)'),
                ('let-initializer-hygiene', "(let sc-global-1 'outer (let sc-global-1 sc-global-1 sc-global-1))", 'outer'),
                ('rest-hygiene', "(let sc-local-0 'outer ((fn sc-global-1 (join sc-local-0 sc-global-1)) 'a 'b))", '(outer a b)'),
            ]))
        verify('lexical-and-global-alpha-hygiene', root)
        root = write('root-module.rbel.md', document(
            '(module root)\n(export)\n(def main (x) x)', [('private-entry', "(main 'ok)", 'ok')]))
        verify('private-module-entry', root)
        write('math.rbel', '(module math)\n(export + /)\n(def + (a b) (join a b))\n(def / (a b) (join b a))\n')
        root = write('operators.rbel.md', document(
            '(import "math.rbel" as math)\n(def main (x) x)', [
                ('qualified-plus', "(math/+ 'a 'b)", '(a . b)'),
                ('qualified-division', "(math// 'a 'b)", '(b . a)'),
                ('fraction-remains-number', '1/3', '1/3'),
                ('unicode-string', '"é世界🦉"', '"é世界🦉"'),
                ('scalar-escape-nul', '(char-code \\u{0})', '0'),
                ('scalar-escape-max', '(char-code \\u{10FFFF})', '1114111'),
                ('actual-unicode-character', '(char-code \\é)', '233'),
                ('string-backslash-rule', '"\\u{41}"', '"u{41}"'),
            ]))
        verify('qualified-arithmetic-and-unicode', root)

        root = write('many-definitions.rbel.md', document(
            '\n'.join(f'(def function-{i} (x) x)' for i in range(600)),
            [('many-top-level-forms', "(function-0 'ok)", 'ok')]))
        verify('six-hundred-located-definitions', root)

        # Located source parsing counts LF once in CRLF and skips original comments.
        located = ['unit-0', chars('located.rbel.md'), [[chars('40'), chars('; comment\r\n\r\n(def main (x) x)\n')]]]
        rows = query(['read-unit', located])
        if text(rows[0][1][1]) != '42':
            raise AssertionError(('located-form-line', rows))
        checks.append('located-form-line')
        control_unit = ['unit-0', chars('control.rbel'), [[chars('42'), chars('(def main (x) "' + chr(1) + '")')]]]
        diagnostic = query(['read-unit', control_unit], success=False)
        if 'control.rbel:42' not in diagnostic:
            raise AssertionError(('bundle-raw-control', diagnostic))
        raw_control = write('raw-control.rbel', '(def main (x) "' + chr(1) + '")')
        try:
            load_bundle([raw_control], query)
        except ValueError as error:
            if 'control' not in str(error): raise
        else:
            raise AssertionError('file raw source control accepted')
        checks.append('bundle-and-file-raw-controls')

        bad_sources = [
            ('private-code', '(import "values.rbel.md" as v)\n(def main () v/private-value)', 'private'),
            ('private-string', '(import "private-text.rbel.md" as guide)\n(def main (x) guide/notes)', 'private'),
            ('string-without-entry', '(string notes "text")', 'entry'),
            ('late-macro-export', "(module late)\n(mac one () t)\n(export main)\n(def main () (one))", 'exports must precede'),
            ('export-local-macro', "(module local)\n(export one)\n(mac one () t)\n(def main () (one))", 'local to their source unit'),
            ('macro-expander-error', "(mac fail (x) (err 'broken))\n(def main (x) (fail x))", 'macro expansion failed'),
            ('private-export', '(import "a.rbel" as a)\n(def main (x) (a/helper x))', 'private'),
            ('duplicate-alias', '(import "a.rbel" as a)\n(import "b.rbel" as a)\n(def main (x) x)', 'alias'),
            ('aliased-legacy', '(import "flat.rbel" as flat)\n(def main (x) x)', 'declared module'),
            ('bare-module', '(import "a.rbel")\n(def main (x) x)', 'alias'),
            ('unknown-export', '(module bad)\n(export missing)\n(def main (x) x)', 'missing'),
            ('duplicate-export', '(module bad)\n(export main main)\n(def main (x) x)', 'duplicate'),
            ('late-module', '(def main (x) x)\n(module late)', 'first'),
            ('known-dead-arity', '(def helper (x) x)\n(def main (x) (if t x (helper x x)))', 'arity'),
            ('primitive-arity', '(def main (x) (car x x))', 'arity'),
            ('syntactic-fn-arity', '(def main (x) ((fn (a) a) x x))', 'arity'),
            ('unknown-binding', '(def main (x) missing)', 'missing'),
            ('bad-scalar-surrogate', '(def main (x) \\u{D800})', 'reading'),
            ('bad-scalar-overflow', '(def main (x) \\u{110000})', 'reading'),
            ('bad-scalar-empty', '(def main (x) \\u{})', 'reading'),
        ]
        for label, source, needle in bad_sources:
            path = write(label + '.rbel', source)
            try:
                bundle = load_bundle([path], query)
                diagnostic = query(['compile-bundle', bundle], 'wat', success=False)
            except (ValueError, AssertionError) as error:
                diagnostic = str(error)
            if needle not in diagnostic or path.name not in diagnostic:
                raise AssertionError((label, diagnostic))
            checks.append(label)
            print('PASS', label, flush=True)
        write('cycle-a.rbel', '(import "cycle-b.rbel")\n(def cycle-a (x) x)')
        cycle = write('cycle-b.rbel', '(import "cycle-a.rbel")\n(def cycle-b (x) x)')
        try:
            load_bundle([cycle], query)
        except ValueError as error:
            if 'cycle' not in str(error): raise
        else:
            raise AssertionError('import cycle accepted')
        checks.append('import-cycle')
        forged = json.loads(json.dumps(main_bundle))
        forged[3].append(['unit-0', chars('invented.rbel'), 'unit-1'])
        diagnostic = query(['compile-bundle', forged], 'wat', success=False)
        if 'edge' not in diagnostic:
            raise AssertionError(('forged-edge', diagnostic))
        checks.append('forged-edge-rejected')
    (OUTPUT / 'results.json').write_text(json.dumps({'passed': True, 'native_checked': not args.portable_only, 'checks': checks}, indent=2)+'\n')
    print(f'{len(checks)} module/source verification groups passed')


if __name__ == '__main__':
    main()
