"""Check typed and optional parameters, identity and live dispatch on native and Wasm."""
import json
import subprocess
import sys

programs = [[binary] for binary in sys.argv[1:3]]
if len(sys.argv) == 4:
    programs.append(["wasmtime", sys.argv[3]])

cases = [
    ("(list ((fn ((t x bel/symbol) y) (list x y)) 'a 'b))", '((a b))'),
    ("(bel/eif e ((fn ((t x bel/symbol)) x) '(not-a-symbol)) (list e) nil)", '(mistype)'),
    ("(bel/eif e ((fn ((t x bel/symbol) y) y) 'a) (list e) nil)", '(underargs)'),
    ("(bel/eif e ((fn ((t x bel/symbol)) x) 'a 'b) (list e) nil)", '(overargs)'),
    ("(let seen (list nil) (let p (fn (x) (bel/xdr seen (bel/join x (bel/cdr seen)))) (list ((fn ((t v p)) v) 'a) seen)))", '(a (nil a))'),
    ("(list (dyn bel/whole (fn (arg) nil) (bel/onerr 'caught (bel/first 1 '(a b)))))", '(caught)'),
    ("(let xs (list (list 'a)) (list (bel/id (bel/car (bel/first 1 xs)) (bel/car xs)) (bel/id (bel/first 1 xs) xs)))", '(t nil)'),
    ("(let f (fn ((t x bel/symbol)) x) (let slot (bel/cddr (bel/car (bel/cadr (bel/cddr f)))) (list (f 'one) (do (bel/xar slot 'bel/pair) (bel/onerr 'caught (f 'two))) (f '(ok)))))", '(one caught (ok))'),
    ('(let slot (bel/cddr (bel/cddr bel/first)) (bel/xar slot \'(list (list \\a))) (list (bel/onerr \'caught (std/json/decode "\\"a\\""))))', '(caught)'),
    ("((fn (x (o y) (o z)) (list x y z)) 'one)", '(one nil nil)'),
    ("((fn (x (o y) (o z)) (list x y z)) 'one 'two)", '(one two nil)'),
    ("((fn (x (o y) (o z)) (list x y z)) 'one nil 'three)", '(one nil three)'),
    ("((fn (x (o x) (o x)) x) 'one 'two)", 'nil'),
    ("(let shared (list 'v) (bel/id shared ((fn ((o x) (o y)) y) nil shared)))", 't'),
    ("(dyn z 'live ((fn (x (o y) (o z)) z) 'a))", 'live'),
    ("(let tail (list 'rest) (bel/id tail (apply (fn ((o x) (o y) . r) r) 'a 'b tail)))", 't'),
    ('(bel/eif e ((fn (x (o y) (o z)) x)) e nil)', 'underargs'),
    ("(bel/eif e ((fn (x (o y) (o z)) x) 'a 'b 'c 'd) e nil)", 'overargs'),
    ("(let seen (list nil) (let p (fn (x) (bel/xdr seen (bel/join x (bel/cdr seen)))) (list ((fn ((t v p) (o y) (o z)) (list v y z)) 'a 'b) seen)))", '((a b nil) (nil a))'),
    ("(let final (list 'o 'z) (let f (list 'lit 'clo nil (list 'x (list 'o 'y) final) 'z) (list (f 'a) (do (bel/xdr (bel/cdr final) (list (list 'quote 'changed))) (f 'a)) (f 'a 'b 'supplied))))", '(nil changed supplied)'),
    ("(let events (list nil) (let f (fn ((o a) (o b (bel/xar events 'ran))) b) (list (f nil nil) (bel/car events) (do (f) (bel/car events)))))", '(nil nil ran)'),
    ("(let rows '((a v) (b w)) (bel/id (bel/mem 'b rows bel/caris) (bel/cdr rows)))", "t"),
    ("(let row (list 'a) (let f bel/caris (let test (fn (v) (f v 'a)) "
     "(list (test row) (do (bel/xar row 'b) (test row))))))", "(t nil)"),
    ("(dyn bel/caris (fn args nil) (bel/mem 'a '((a v)) bel/caris))", "nil"),
    ("(let row (list 'a) (let f bel/join (let result (f row nil) (bel/id row (bel/car result)))))", "t"),
    ("(let f bel/nth (let xs (list (list 'a) (list 'b)) (bel/id (f 2 xs) (bel/cadr xs))))", "t"),
    ("(let f bel/drop (let xs (list 'a 'b) (bel/id (f 1 xs) (bel/cdr xs))))", "t"),
    ("(let f bel/whole (list (f -1) (f 0) (f 1/2) (f 2)))", "(nil t nil t)"),
    ("(let f bel/caris (list (f '(a) 'a) (f '(a) 'a (fn args nil))))", "(t nil)"),
    ("(let f (fn (x y) (bel/id x y)) (bel/onerr 'caught (f 'x)))", "caught"),
    ("(let f bel/get (let xs '((a 1) (b 2)) (bel/id (f 'b xs) (bel/cadr xs))))", "t"),
    ("(let f (fn (x . rest) rest) (let xs (list 'head 'tail) (bel/id (apply f xs) (bel/cdr xs))))", "t"),
    ("(let n (rbel/integer/from-text \"9007199254740993\") "
     "(let rows (list (list n 'v)) (bel/id (bel/mem n rows bel/caris) rows)))", "t"),
    ("(let f (fn (x y) (list x y)) (list (apply f '(a b)) (apply f 'a '(b))))", "((a b) (a b))"),
    ("(bel/prs '(one (2 3) (two . three)))", '"(one (2 3) (two . three))"'),
]
for expr, expected in cases:
    for cmd in programs:
        run = subprocess.run([*cmd, '--eval', expr], capture_output=True,
                             text=True, timeout=120)
        if run.returncode or run.stdout != expected + '\n':
            raise SystemExit(f'{cmd} {expr} {run.stdout!r} {run.stderr[-300:]}')
    print(json.dumps(dict(expression=expr, output=expected)), flush=True)
