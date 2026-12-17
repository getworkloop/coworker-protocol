"""Exercise dispatch, guards and argument identity on native and Wasm."""
import json
import subprocess
import sys

programs = [[binary] for binary in sys.argv[1:3]]
if len(sys.argv) == 4:
    programs.append(["wasmtime", sys.argv[3]])

cases = [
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
