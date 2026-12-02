"""Exercise the loaded library's shared pairs, runtime bindings and effects."""
from pathlib import Path
import os
import subprocess
import sys
from tempfile import TemporaryDirectory

cmd = sys.argv[1:]
if not cmd:
    raise SystemExit('usage: python3 check-library.py /path/to/rbel')
timeout = float(os.environ.get('RBEL_CHECK_TIMEOUT', '300'))
checks = {
    'document-shared-labels': """(with (xs '(#1=(a) #1) cyc '#1=(a . #1))
        (and (id (car xs) (cadr xs)) (id cyc (cdr cyc)) (id (car cyc) 'a)
             (id '¦hello world¦ (sym "hello world"))))""",
    'table-and-sorting': """(let tab (table '((a . b)))
        (set (tab 'a) 'changed)
        (= (list (tab 'a) (tab 'absent 'default) (dedup '(a a b c b))
                 (sort (fn (x y) (id x 'a)) '(b a)))
           '(changed default (a b c) (a b))))""",
    'iteration': "(let xs nil (repeat 2 (push 'a xs)) (= xs '(a a)))",
    'address-atoms': """(= (map nom '(cwp://example.org/path ~@/grants/foo ~runtime/example))
                         '("cwp://example.org/path" "~@/grants/foo" "~runtime/example"))""",
    'dynamic-and-live-definitions': """(let dyn-result (dyn x nil (no t))
        (let tested (let keys nil
                      (list (get 'b '((a . one) (b . two))
                                 (fn (x y) (set keys (cons x keys)) (id x y)))
                            keys))
          (let original get
            (set find (fn args 'changed))
            (and dyn-result (= tested '((b . two) (b a)))
                 (id (original 'a '((a . original))) 'changed)))))""",
    'mutable-function-body': """(let original get
        (let before (original 'a '((a . found)))
          (xar (cddr (cddr original)) '(quote changed))
          (and (= before '(a . found)) (id (original 'a '((a . found))) 'changed))))""",
    'cycle-print-and-read': """(let x (join 'a)
        (xdr x x)
        (let q (newq)
          (print x q)
          (and (= (car q) "#1=(a . #1)")
               (let y (read q)
                 (xar y 'mutated)
                 (and (id y (cdr y)) (id (car (cdr y)) 'mutated))))))""",
    'shared-print-and-read': """(let leaf '(b)
        (let q (newq)
          (print (list leaf leaf) q)
          (and (= (car q) "(#1=(b) #1)")
               (let ys (read q) (id (car ys) (cadr ys))))))""",
}
with TemporaryDirectory() as directory:
    for name, expression in checks.items():
        Path(directory, 'check.bel').write_text(f'(set result {expression})\n')
        proc = subprocess.run([*cmd, '--eval', '(load "check.bel")', 'result'], cwd=directory,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=timeout)
        if proc.returncode or proc.stdout.splitlines()[-1:] != [b't']:
            raise SystemExit(f'{name} failed: {proc.stdout!r} {proc.stderr!r}')
        print(name, flush=True)
