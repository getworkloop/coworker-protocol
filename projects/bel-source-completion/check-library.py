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
    'numeric-aliases-and-guards': """(let n (list t t t)
        (let result (simplify (list '+ n i1))
          (let quotient (cadr result)
            (xar n 'changed)
            (and (= quotient '(t t t)) (no (id quotient n))
                 (id (cddr quotient) i1) (id (caddr result) i1)
                 (id (cadr (simplify (list '- i1 i1))) i1)
                 (id (car (simplify (list '- nil i1))) '+)
                 (let original i+
                   (set append (fn args 'replaced))
                   (id (original '(t) '(t)) 'replaced))))))""",
    'array-elements-and-subarrays': """(let a (array '(2 3) 'empty)
        (set (a 1 2) 'marked)
        (let row (a 1)
          (swap (a 1) (a 2))
          (and (id row (a 2)) (id (a 2 2) 'marked) (id (a 1 2) 'empty))))""",
    'template-defaults-and-readas': """(do
        (tem point x 'default y (join 'fresh))
        (with (p (make point x 'set) q (make point))
          (let restored (readas 'point (list "(lit tab (x . saved))"))
            (and (id (p 'x) 'set) (id (q 'x) 'default)
                 (no (id (p 'y) (q 'y))) (id (restored 'x) 'saved)
                 (id (car (restored 'y)) 'fresh)))))""",
    'withfile-and-readall': """(do (to "items.bel" (pr "a nil (b . c)"))
        (= (from "items.bel" (readall)) '(a nil (b . c))))""",
    'constructors-and-markers': """(and (id (car (uvar)) vmark)
        (id (car (car forms)) smark)
        (= (parameters '(x . rest)) '(x rest))
        (id (applyprim 'car '((working)) nil nil (list nil globe)) 'working))""",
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
        (let body (cddr (cddr original))
          (with (saved (car body) before (original 'a '((a . found))))
            (xar body '(quote changed))
            (let after (original 'a '((a . found)))
              (xar body saved)
              (and (= before '(a . found)) (id after 'changed))))))""",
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
selected = os.environ.get('RBEL_CHECK_CASE')
if selected is not None:
    names = [name.strip() for name in selected.split(',')]
    unknown = set(names) - checks.keys()
    if unknown:
        raise SystemExit(f'Unknown library checks {sorted(unknown)}')
    checks = {name: expression for name, expression in checks.items() if name in names}
with TemporaryDirectory() as directory:
    for name, expression in checks.items():
        Path(directory, 'check.bel').write_text(f'(set result {expression})\n')
        proc = subprocess.run([*cmd, '--eval', '(load "check.bel")', '(if result "pass" "fail")'], cwd=directory,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=timeout)
        if proc.returncode or proc.stdout.splitlines()[-1:] != [b'"pass"']:
            raise SystemExit(f'{name} failed: {proc.stdout!r} {proc.stderr!r}')
        print(name, flush=True)
