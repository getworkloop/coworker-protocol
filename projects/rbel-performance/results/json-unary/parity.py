"""Compare unary addition, subtraction and decoder behavior in fresh processes."""
import json
import subprocess
import sys

from mutation import expression

baseline, candidate, wasm = sys.argv[1:]
programs = [[baseline], [candidate], ['wasmtime', wasm]]
# Check the same expression, returning the text of the symbol so that
# the CLI can display it after an in-place edit invalidates fast printing.
mutation_name = f'(bel/nom {expression})'
cases = [
    '(list (+) (+ 0) (+ 1) (+ 32) (+ 1 2) (+ 1 2 3))',
    '(list (+ -1) (+ 1/2) (+ -3/4) (+ 3+2i))',
    '(list (- 1) (- 32 1) (- 1 32) (- 1 1) (- 2 0) (- 2 1 1))',
    '(let x 32 (list (= (+ x) x) (bel/id (+ x) x) (bel/id (+ x) (+ x))))',
    '(let x 1 (let result (+ x) (list (bel/id (bel/caddr (bel/numr result)) bel/i1) (bel/id (bel/cadr (bel/numr result)) bel/i1))))',
    '(let x 32 (let y (+ x) (bel/xar (bel/cadr (bel/numr x)) nil) (= y 32)))',
    '(let x 32 (let y (+ x) (bel/xar (bel/cadr (bel/numr y)) nil) (= x 32)))',
    '(bel/onerr \'caught (+ \'invalid))',
    '(dyn + (fn args \'rebound) (+ 1))',
    '(dyn + (fn args 0) (- 32 1))',
    '(dyn bel/inv (fn args 0) (- 32 1))',
    '(dyn bel/buildnum (fn args 4) (+ 32))',
    '(dyn bel/foldr (fn args 4) (+ 32))',
    '(let x + (do (set + (fn args 7)) (list (+ 1) (x 1))))',
    '(let slot (bel/cddr (bel/cddr bel/first)) (bel/xar slot \'(list (list \\a))) (bel/onerr \'caught (std/json/decode "\\"a\\"")))',
    '(bel/onerr \'caught (dyn bel/whole (fn args nil) (std/json/decode "\\"a\\"")))',
    '(bel/onerr \'caught (dyn bel/snap (fn args \'(one bad-tail)) (std/json/decode "\\"a\\"")))',
    mutation_name,
]
for expr in cases:
    outputs = []
    for cmd in programs:
        run = subprocess.run([*cmd, '--eval', expr], capture_output=True, timeout=420)
        if run.returncode:
            raise SystemExit(f'{expr} failed: {run.stderr[-300:]}')
        outputs.append(run.stdout)
    if len(set(outputs)) != 1:
        raise SystemExit(f'{expr} differed: {outputs}')
    if expr == mutation_name and outputs[0] != b'"replaced"\n':
        raise SystemExit(f'Unexpected result of in-place edit: {outputs}')
    print(json.dumps(dict(expression=expr, output=outputs[0].decode())), flush=True)
