"""Compare live parameter binding on native main, trial and trial Wasm."""
import json
import subprocess
import sys

baseline, candidate, wasm = sys.argv[1:]
cases = [
    ("(let f (fn (x (o y 'default)) (list x y)) (list (f 'a) (f 'a nil)))",
     "((a default) (a nil))"),
    ("(let f (fn (x (o y (err 'forced))) y) (list (f nil 'ok) (onerr 'caught (f nil))))",
     "(ok caught)"),
    ("(let f (fn (x|whole) x) (list (f 1) (onerr 'caught (f 'bad))))",
     "(1 caught)"),
    ("(let f (fn (x|whole) x) (dyn whole (fn (arg) t) (f 'accepted)))",
     "accepted"),
    ("(let f (fn (x (o y (car (get 'k '((k v)))))) y) (list (f nil) (f nil 'arg)))",
     "(k arg)"),
    ("(let p (list 'x) (let f (list 'lit 'clo nil p 'x) "
     "(list (f 'before) (do (xar p '(o x 'after)) (f)))))", "(before after)"),
    ("(let rows '((a v)) (id (mem 'a rows caris) rows))", "t"),
    ("(dyn caris (fn args nil) (mem 'a '((a v)) caris))", "nil"),
]
for expr, expected in cases:
    for cmd in ([baseline], [candidate], ['wasmtime', wasm]):
        run = subprocess.run([*cmd, '--eval', expr], capture_output=True,
                             text=True, timeout=120)
        if run.returncode or run.stdout != expected + '\n':
            raise SystemExit(f'{cmd} {expr} {run.stdout!r} {run.stderr[-300:]}')
    print(json.dumps(dict(expression=expr, output=expected)), flush=True)
