"""Check typed and optional parameters, identity and live dispatch on native and Wasm."""
import json
import subprocess
import sys

programs = [[binary] for binary in sys.argv[1:3]]
if len(sys.argv) == 4:
    programs.append(["wasmtime", sys.argv[3]])

cases = [
    ("(list ((fn ((t x symbol) y) (list x y)) 'a 'b))", '((a b))'),
    ("(eif e ((fn ((t x symbol)) x) '(not-a-symbol)) (list e) nil)", '(mistype)'),
    ("(eif e ((fn ((t x symbol) y) y) 'a) (list e) nil)", '(underargs)'),
    ("(eif e ((fn ((t x symbol)) x) 'a 'b) (list e) nil)", '(overargs)'),
    ("(let seen (list nil) (let p (fn (x) (xdr seen (join x (cdr seen)))) (list ((fn ((t v p)) v) 'a) seen)))", '(a (nil a))'),
    ("(list (dyn whole (fn (arg) nil) (onerr 'caught (first 1 '(a b)))))", '(caught)'),
    ("(let xs (list (list 'a)) (list (id (car (first 1 xs)) (car xs)) (id (first 1 xs) xs)))", '(t nil)'),
    ("(let f (fn ((t x symbol)) x) (let slot (cddr (car (cadr (cddr f)))) (list (f 'one) (do (xar slot 'pair) (onerr 'caught (f 'two))) (f '(ok)))))", '(one caught (ok))'),
    ('(let slot (cddr (cddr first)) (xar slot \'(list (list \\a))) (list (onerr \'caught (std/json/decode "\\"a\\""))))', '(caught)'),
    ("((fn (x (o y) (o z)) (list x y z)) 'one)", '(one nil nil)'),
    ("((fn (x (o y) (o z)) (list x y z)) 'one 'two)", '(one two nil)'),
    ("((fn (x (o y) (o z)) (list x y z)) 'one nil 'three)", '(one nil three)'),
    ("((fn (x (o x) (o x)) x) 'one 'two)", 'nil'),
    ("(let shared (list 'v) (id shared ((fn ((o x) (o y)) y) nil shared)))", 't'),
    ("(dyn z 'live ((fn (x (o y) (o z)) z) 'a))", 'live'),
    ("(let tail (list 'rest) (id tail (apply (fn ((o x) (o y) . r) r) 'a 'b tail)))", 't'),
    ('(eif e ((fn (x (o y) (o z)) x)) e nil)', 'underargs'),
    ("(eif e ((fn (x (o y) (o z)) x) 'a 'b 'c 'd) e nil)", 'overargs'),
    ("(let seen (list nil) (let p (fn (x) (xdr seen (join x (cdr seen)))) (list ((fn ((t v p) (o y) (o z)) (list v y z)) 'a 'b) seen)))", '((a b nil) (nil a))'),
    ("(let final (list 'o 'z) (let f (list 'lit 'clo nil (list 'x (list 'o 'y) final) 'z) (list (f 'a) (do (xdr (cdr final) (list (list 'quote 'changed))) (f 'a)) (f 'a 'b 'supplied))))", '(nil changed supplied)'),
    ("(let events (list nil) (let f (fn ((o a) (o b (xar events 'ran))) b) (list (f nil nil) (car events) (do (f) (car events)))))", '(nil nil ran)'),
    ("(let rows '((a v) (b w)) (id (mem 'b rows caris) (cdr rows)))", "t"),
    ("(let row (list 'a) (let f caris (let test (fn (v) (f v 'a)) "
     "(list (test row) (do (xar row 'b) (test row))))))", "(t nil)"),
    ("(dyn caris (fn args nil) (mem 'a '((a v)) caris))", "nil"),
    ("(let row (list 'a) (let f join (let result (f row nil) (id row (car result)))))", "t"),
    ("(let f nth (let xs (list (list 'a) (list 'b)) (id (f 2 xs) (cadr xs))))", "t"),
    ("(let f drop (let xs (list 'a 'b) (id (f 1 xs) (cdr xs))))", "t"),
    ("(let f whole (list (f -1) (f 0) (f 1/2) (f 2)))", "(nil t nil t)"),
    ("(let f caris (list (f '(a) 'a) (f '(a) 'a (fn args nil))))", "(t nil)"),
    ("(let f (fn (x y) (id x y)) (onerr 'caught (f 'x)))", "caught"),
    ("(let f get (let xs '((a 1) (b 2)) (id (f 'b xs) (cadr xs))))", "t"),
    ("(let f (fn (x . rest) rest) (let xs (list 'head 'tail) (id (apply f xs) (cdr xs))))", "t"),
    ("(let n (rbel/integer/from-text \"9007199254740993\") "
     "(let rows (list (list n 'v)) (id (mem n rows caris) rows)))", "t"),
    ("(let f (fn (x y) (list x y)) (list (apply f '(a b)) (apply f 'a '(b))))", "((a b) (a b))"),
    ("(prs '(one (2 3) (two . three)))", '"(one (2 3) (two . three))"'),
]
for expr, expected in cases:
    for cmd in programs:
        run = subprocess.run([*cmd, '--eval', expr], capture_output=True,
                             text=True, timeout=120)
        if run.returncode or run.stdout != expected + '\n':
            raise SystemExit(f'{cmd} {expr} {run.stdout!r} {run.stderr[-300:]}')
    print(json.dumps(dict(expression=expr, output=expected)), flush=True)
