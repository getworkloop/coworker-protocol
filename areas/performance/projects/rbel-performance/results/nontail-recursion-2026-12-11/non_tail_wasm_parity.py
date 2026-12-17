import json
import subprocess
from pathlib import Path

root = Path.home() / 'code/getworkloop/coworker-protocol--json-nontail'
out = Path.home() / 'pgo-followup-studio'
cases = [
    "(do (def probe (xs) (if (no xs) nil (cons (car xs) (probe (cdr xs))))) (probe '(a b c)))",
    "(do (def probe (xs) (if (no xs) nil (cons (car xs) (probe (cdr xs))))) (dyn cons (fn (a b) 'changed) (probe '(a b))))",
    "(do (def probe (xs) (if (no xs) nil (cons (car xs) (probe (cdr xs))))) (onerr 'caught (probe 'bad)))",
    "(do (def tree-copy (xs) (if (atom xs) xs (cons (tree-copy (car xs)) (tree-copy (cdr xs))))) (tree-copy '(a (b c) d)))",
    r'(list (std/json/decode "[1,true,null]") (onerr (quote invalid) (std/json/decode "[1,")))',
]
results = []
for expression in cases:
    observed = {}
    for name, command in (
        ('baseline', [str(out / 'pgo-5df')]),
        ('candidate', [str(out / 'non-tail-candidate')]),
        ('wasm', ['wasmtime', str(out / 'non-tail.wasm')]),
    ):
        result = subprocess.run(command + ['--eval', expression], cwd=root,
                                capture_output=True, text=True, timeout=180)
        observed[name] = {'exit': result.returncode, 'stdout': result.stdout, 'stderr': result.stderr}
    results.append({'expression': expression, 'outputs': observed})
    if len({(r['exit'], r['stdout'], r['stderr']) for r in observed.values()}) != 1:
        (out / 'non-tail-parity.json').write_text(json.dumps(results, indent=2))
        raise SystemExit('native/wasm behavior differs')
(out / 'non-tail-parity.json').write_text(json.dumps(results, indent=2))
print(f'{len(results)} native/wasm cases agree')
