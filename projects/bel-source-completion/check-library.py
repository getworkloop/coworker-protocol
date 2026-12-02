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
    'public-control-constructors': """(do
        (form uneval ((value) env s r m) (mev s (cons value r) m))
        (and (id (uneval an-unbound-operand) 'an-unbound-operand)
             (id (dyn x 'a (do (set x 'b) x)) 'b)
             (id (dyn rbel/outer 'kept (dyn x 'middle (do (set x rbel/outer) x))) 'kept)
             (let alias do (id (alias 'ignored 'kept) 'kept))
             (let do (macro args (list 'quote x))
               (id (dyn x 'rebound (do)) 'rebound))))""",
    'mutated-do-observes-dynamic-bindings': """(let saved do
        (set x 'fallback)
        (let slot (cddr (cddr (caddr saved)))
          (let original (car slot)
            (with (probe (fn () (dyn x 'changed (saved)))
                   restore (fn (value)
                             ((fn (ignored) (id value 'changed)) (xar slot original))))
              ((fn (ignored) (restore (probe))) (xar slot '(list 'quote x)))))))""",
    'replaced-do-helper-observes-dynamic-bindings': """(let saved do
        (set x 'global)
        (unsafeset reduce (fn args (list 'quote x)))
        (id (dyn x 'dynamic (saved 'a 'b)) 'dynamic))""",
    'mutated-do-helper-observes-dynamic-bindings': """(let saved do
        (set x 'global)
        (let slot (cddr (cddr reduce))
          (let original (car slot)
            (with (probe (fn () (dyn x 'dynamic (saved 'a 'b)))
                   check (fn (ignored value) (id value 'dynamic)))
              (let restore (fn (value) (check (xar slot original) value))
                (let invoke (fn (ignored) (restore (probe)))
                  (invoke (xar slot '(list 'quote x)))))))))""",
    'dynamic-do-callback-observes-dynamic-bindings': """(let callback (fn (left right) (list 'quote y))
        (set y 'global)
        (let saved do
          (id (dyn f callback (dyn y 'dynamic (saved 'a 'b))) 'dynamic)))""",
    'do-observes-a-registered-fn-form': """(with
        (saved do registry (get 'forms globe id)
         reducer (fn args (list 'quote (car args)))
         handler (fn (operands env stack results machine)
                   (mev stack (cons (cdr (binding 'y stack)) results) machine)))
        (let original (cdr registry)
          (let check (fn (value ignored) (id value 'dynamic))
            (let probe (fn (ignored)
                         (check (dyn reduce reducer (dyn y 'dynamic (saved 'a 'b)))
                                (xdr registry original)))
              (probe (xdr registry (cons (cons 'fn handler) original)))))))""",
    'fn-captures-caller-and-observes-helpers': """(and
        (let scope 'captured (id ((fn () scope)) 'captured))
        (let list 'captured (id ((fn () list)) 'captured))
        (let maker fn
          (unsafeset bquote (macro ignored (list 'quote (list 'quote 'changed))))
          (id (maker () 'original) 'changed)))""",
    'fn-observes-mutated-transformer-helper': """(let maker fn
        (let helper (fn ignored (list 'quote (list 'quote 'mutated)))
          (xar (cddr bquote) helper)
          (id (maker () 'original) 'mutated)))""",
    'public-aif-and-sigerr': """(and
        (eif message (sigerr 'sample nil nil (list nil globe)) (id message 'no-err) nil)
        (let handler (fn (m) (list 'handled m))
          (let s (list (list (list smark 'bind (cons 'err handler)) nil))
            (= (sigerr 'payload s nil (list nil globe)) '(handled payload))))
        (let original aif
          (unsafeset iflet (macro args (list 'quote 'changed)))
          (id (original nil nil) 'changed)))""",
    'one-based-indexing': """(with (xs (list (list 'a) (list 'b)) replacement (list 'new))
        (and (id (nth 2 xs) (cadr xs)) (id (drop 1 xs) (cdr xs)) (id (drop 0 xs) xs)
             (eif msg (nth 3 xs) (id msg 'mistype) nil)
             (eif msg (drop -1 xs) (id msg 'mistype) nil)
             (id (set (nth 2 xs) replacement) replacement) (id (cadr xs) replacement)))""",
    'comparison-registration': """(and (id (< 0 1 2) t) (id (> 2 1 0) t)
        (<= 0 1 1 2) (>= 2 2 0) (no (< 2 1)) (int 3) (no (pint 0))
        (do (com real (fn args nil)) (no (< 1 2))))""",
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
    'cycle-through-car': """(let self (join nil nil)
        (xar self self)
        (let q (newq)
          (print self q)
          (and (= (car q) "#1=(#1)")
               (let restored (read q)
                 (xdr restored 'tail)
                 (and (id restored (car restored))
                      (id (cdr (car restored)) 'tail))))))""",
    'shared-tail-print-and-read': """(let shared-tail (list 'tail)
        (let q (newq)
          (print (list (join 'left shared-tail) (join 'right shared-tail)) q)
          (and (= (car q) "((left . #1=(tail)) (right . #1))")
               (let restored (read q)
                 (let tail-a (cdr (car restored))
                   (xar tail-a 'mutated)
                   (and (id tail-a (cdr (cadr restored)))
                        (id (cadr (cadr restored)) 'mutated)))))))""",
    'shared-print-and-read': """(let leaf '(b)
        (let q (newq)
          (print (list leaf leaf) q)
          (and (= (car q) "(#1=(b) #1)")
               (let ys (read q) (id (car ys) (cadr ys))))))""",
}
def bel_string(text):
    return '"' + text.replace('\\', '\\\\').replace('"', '\\"') + '"'


for name, expression, printed in [
    ('empty', 'nil', 'nil'),
    ('character-space', r'\sp', '\\ '),
    ('character-lf', r'\lf', '\\\n'),
    ('escaped-symbol', '(sym ' + bel_string('a b¦c\\d') + ')', '¦a b\\¦c\\\\d¦'),
    ('quoted-string', bel_string('a"b\\c'), bel_string('a"b\\c')),
    ('proper-list', "'(a b)", '(a b)'),
    ('dotted-list', "'(a . b)", '(a . b)'),
    ('negative-rational', '-3/2', '-3/2'),
    ('decimal', '0.5', '1/2'),
    ('complex', '-2+3i', '-2+3i'),
]:
    checks['queue-' + name] = f"""(with (value {expression} q (newq))
        (print value q)
        (and (= (car q) {bel_string(printed)})
             (= (read q) value)))"""

selected = os.environ.get('RBEL_CHECK_CASE')
if selected is not None:
    names = [name.strip() for name in selected.split(',')]
    unknown = set(names) - checks.keys()
    if unknown:
        raise SystemExit(f'Unknown library checks {sorted(unknown)}')
    checks = {name: expression for name, expression in checks.items() if name in names}
with TemporaryDirectory() as directory:
    for name, expression in checks.items():
        path = Path(directory, 'check.bel')
        marker = Path(directory, f'verified-{name}')
        # Each successful assertion creates its own empty file. This also
        # proves evaluation reached the assertion on a quiet file entry point.
        path.write_text(f'(set result {expression})\n'
                        f'(set verified (if result (cls (ops "{marker.name}" (quote out))) (err (quote failed))))\n')
        try:
            proc = subprocess.run([*cmd, path.name], cwd=directory,
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=timeout)
        except subprocess.TimeoutExpired:
            raise SystemExit(f'{name} timed out after {timeout:g}s')
        if proc.returncode or proc.stdout or not marker.is_file():
            raise SystemExit(f'{name} failed: {proc.stdout!r} {proc.stderr!r}')
        print(name, flush=True)
