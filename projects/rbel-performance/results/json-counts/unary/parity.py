"""Compare numeric predicates, list identity, mutation, and rendered numbers."""
import json
import subprocess
import sys

programs = [[binary] for binary in sys.argv[1:3]]
if len(sys.argv) == 4:
    programs.append(['wasmtime', sys.argv[3]])
cases = [
    "(list (whole 0) (whole 1) (whole 32) (whole 999) (whole -1) (whole 1/2) (whole 3+2i))",
    "(list (pint 0) (pint 1) (pint -1) (int -1) (int 1/3) (real 1/2) (number 1+2i))",
    "(list (< 0 1 2) (> 32 1 0) (<= 1 1) (>= 2 3) (< 1/2 1) (> 0 -1))",
    "(let xs (list (list 'a) (list 'b)) (list (id (nth 2 xs) (cadr xs)) (id (drop 1 xs) (cdr xs)) (id (drop 0 xs) xs)))",
    "(list (onerr 'bad (first -1 '(a))) (onerr 'bad (first 1/2 '(a))) (first 0 '(a)))",
    "(let n 2 (let c (cadr (numr n)) (let before (first n '(a b c)) (xdr c nil) (list before (first n '(a b c))))))",
    "(dyn whole (fn args nil) (onerr 'type-error (first 2 '(a b))))",
    "(list (prs 0) (prs 1) (prs 32) (prs 999) (prs -1) (prs 1/2) (prs 3+2i))",
    "(prs '(one (2 3) (two . three)))",
    "(list (prs (first 3 '(1 2 3 4))) (prs (drop 1 '(1 2 3))) (prs (nth 1 '(1 2))))",
]
for expr in cases:
    outputs = []
    for cmd in programs:
        result = subprocess.run([*cmd, '--eval', expr], capture_output=True,
                                text=True, timeout=120)
        if result.returncode:
            raise SystemExit(f'{cmd} {expr} {result.stderr[-300:]}')
        outputs.append(result.stdout)
    if not outputs[0].strip() or len(set(outputs)) != 1:
        raise SystemExit(f'{expr} {outputs}')
    print(json.dumps(dict(expression=expr, output=outputs[0])), flush=True)
