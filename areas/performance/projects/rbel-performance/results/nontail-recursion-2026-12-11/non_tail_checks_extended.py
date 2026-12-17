import subprocess
from pathlib import Path

root = Path.home() / 'pgo-followup-studio'
cases = [
    "(do (def probe (xs) (if (no xs) nil (cons (car xs) (probe (cdr xs))))) (probe '(a b c)))",
    "(do (def probe (xs) (if (no xs) nil (cons (car xs) (probe (cdr xs))))) (dyn cons (fn (a b) 'changed) (probe '(a b))))",
    "(do (def probe (xs) (if (no xs) nil (cons (car xs) (probe (cdr xs))))) (dyn probe (fn (xs) 'rebound) (probe '(a b))))",
    "(do (def probe (xs) (if (no xs) nil (cons (car xs) (probe (cdr xs))))) (onerr 'caught (probe 'bad)))",
    "(do (def probe (xs) (if (no xs) nil (cons (car xs) (probe (cdr xs))))) (len (probe chars)))",
    "(do (def probe (xs) (if (no xs) nil (cons (car xs) (probe (cdr xs))))) (let original (list 'shared) (id (car (probe (list original))) original)))",
    "(do (def tree-copy (xs) (if (atom xs) xs (cons (tree-copy (car xs)) (tree-copy (cdr xs))))) (tree-copy '(a (b c) d)))",
    "(let x 'outer (list ((fn (x) x) 'inner) x))",
    r'(std/json/decode "{\"a\":true}")',
]
records = []
for expr in cases:
    results = []
    for binary in ('pgo-5df', 'non-tail-candidate'):
        run = subprocess.run([str(root / binary), '--eval', expr], capture_output=True,
                             text=True, timeout=30)
        results.append((run.returncode, run.stdout.strip(), run.stderr.strip()))
    records.append(f'{expr}\n{results!r}\n')
    if results[0] != results[1]:
        (root / 'non-tail-check.log').write_text('\n'.join(records))
        raise SystemExit('baseline and candidate differ')
(root / 'non-tail-check.log').write_text('\n'.join(records))
