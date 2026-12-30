"""Exercise real CLI dispatch, whole-list completion and public error handling."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile


def check(name, source, rows, error=None):
    with tempfile.NamedTemporaryFile('w', dir='.', suffix='.rbel.md') as doc:
        doc.write(f"```rbel code\n(namespace nil)\n{source}\n```\n")
        doc.flush()
        for mode in ('baseline', 'planner'):
            proc = subprocess.run([sys.argv[1], Path(doc.name).name], capture_output=True,
                                  text=True, timeout=30,
                                  env=dict(os.environ, RBEL_BUILD_MODE=mode, RBEL_PLANNER_STATS='1'))
            stats = dict(re.findall(r'(keep_\w+)=(\d+)', proc.stderr))
            if error:
                # Confirm the failing callback reached the batched path before fallback.
                if (not proc.returncode or error not in proc.stderr
                        or int(stats.get('keep_failed', '0')) < 1):
                    raise AssertionError((name, mode, proc.returncode, proc.stderr))
            elif (proc.returncode or stats.get('keep_failed') != '0'
                  or stats.get('keep_batched') != str(len(rows))
                  or stats.get('keep_rows') != str(sum(rows))):
                raise AssertionError((name, mode, proc.returncode, proc.stderr))
            print(name, mode, 'passed')


for n in (1024, 1025, 2040, 2048, 2049, 2100, 10000):
    # Mark both sides of every batch boundary. Compare the complete
    # ordered result and keep the old input live across a result edit.
    data = ['remove' if i % 1024 in (0, 1023) else f'x{i}' for i in range(n)]
    expected = ' '.join(x for x in data if x != 'remove')
    check(f'boundaries-{n}', f"""
(define-function without (items key)
  (filter items (function (item) (not (= item key)))))
(do
  (set rows '({' '.join(data)}))
  (set answer (without rows 'remove))
  (unless (and (= answer '({expected}))
               (not (identical? answer (rest rows))))
    (error 'wrong-result))
  (bel/xar answer 'changed)
  (unless (= (second rows) 'x1) (error 'input-mutated))
  nil)""", [] if n == 1024 else [n])

check('live shared cells', f"""
(define-function run-check (rows)
  (let shared (first rows)
    (let test (function (x) (identical? x shared))
      (let result (filter rows test)
        (bel/xar shared 'changed)
        (and (= result '((changed) (changed)))
             (identical? (first result) (second result)))))))
(let cell (list 'old)
  (unless (run-check (prepend (append '({'skip '*2048}) (list cell)) cell))
    (error 'lost-alias)))""", [2050])

# The callback raises only after passing the first batch boundary.
check('late error', f"""
(filter '({'skip '*1030} stop)
  (function (x) (if (= x 'stop) (error 'late-keep-error) nil)))""", [], 'late-keep-error')
