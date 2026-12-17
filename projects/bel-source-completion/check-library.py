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
        (form uneval ((value) env s r m) (mev s (bel/cons value r) m))
        (and (id (uneval an-unbound-operand) 'an-unbound-operand)
             (id (dyn x 'a (do (set x 'b) x)) 'b)
             (id (dyn rbel/outer 'kept (dyn x 'middle (do (set x rbel/outer) x))) 'kept)
             (let alias do (id (alias 'ignored 'kept) 'kept))
             (let do (macro args (list 'quote x))
               (id (dyn x 'rebound (do)) 'rebound))))""",
    'mutated-do-observes-dynamic-bindings': """(let saved do
        (set x 'fallback)
        (let slot (cddr (cddr (bel/caddr saved)))
          (let original (bel/car slot)
            (bel/with (probe (fn () (dyn x 'changed (saved)))
                   restore (fn (value)
                             ((fn (ignored) (id value 'changed)) (xar slot original))))
              ((fn (ignored) (restore (probe))) (xar slot '(list 'quote x)))))))""",
    'replaced-do-helper-observes-dynamic-bindings': """(let saved do
        (set x 'global)
        (rbel/set-unsafe bel/reduce (fn args (list 'quote x)))
        (id (dyn x 'dynamic (saved 'a 'b)) 'dynamic))""",
    'mutated-do-helper-observes-dynamic-bindings': """(let saved do
        (set x 'global)
        (let slot (cddr (cddr bel/reduce))
          (let original (bel/car slot)
            (bel/with (probe (fn () (dyn x 'dynamic (saved 'a 'b)))
                   check (fn (ignored value) (id value 'dynamic)))
              (let restore (fn (value) (check (xar slot original) value))
                (let invoke (fn (ignored) (restore (probe)))
                  (invoke (xar slot '(list 'quote x)))))))))""",
    'dynamic-do-callback-observes-dynamic-bindings': """(let callback (fn (left right) (list 'quote y))
        (set y 'global)
        (let saved do
          (id (dyn f callback (dyn y 'dynamic (saved 'a 'b))) 'dynamic)))""",
    'do-observes-a-registered-fn-form': """(bel/with
        (saved do registry (get 'forms globe id)
         reducer (fn args (list 'quote (bel/car args)))
         handler (fn (operands env stack results machine)
                   (mev stack (bel/cons (bel/cdr (binding 'y stack)) results) machine)))
        (let original (bel/cdr registry)
          (let check (fn (value ignored) (id value 'dynamic))
            (let probe (fn (ignored)
                         (check (dyn bel/reduce reducer (dyn y 'dynamic (saved 'a 'b)))
                                (xdr registry original)))
              (probe (xdr registry (bel/cons (bel/cons 'fn handler) original)))))))""",
    'fn-captures-caller-and-observes-helpers': """(and
        (let scope 'captured (id ((fn () scope)) 'captured))
        (let list 'captured (id ((fn () list)) 'captured))
        (let maker fn
          (rbel/set-unsafe bquote (macro ignored (list 'quote (list 'quote 'changed))))
          (id (maker () 'original) 'changed)))""",
    'fn-observes-mutated-transformer-helper': """(let maker fn
        (let helper (fn ignored (list 'quote (list 'quote 'mutated)))
          (xar (cddr bquote) helper)
          (id (maker () 'original) 'mutated)))""",
    'public-aif-and-sigerr': """(and
        (eif message (sigerr 'sample nil nil (list nil globe)) (id message 'no-err) nil)
        (let handler (fn (m) (list 'handled m))
          (let s (list (list (list smark 'bind (bel/cons 'err handler)) nil))
            (= (sigerr 'payload s nil (list nil globe)) '(handled payload))))
        (let original aif
          (rbel/set-unsafe iflet (macro args (list 'quote 'changed)))
          (id (original nil nil) 'changed)))""",
    'all-and-remove': """(and
        (id (all? nil (fn (x) (err 'empty))) t)
        (id (all? '(a b) (fn (x) x)) t)
        (no (all? '(nil a) (fn (x) (if x (err 'past-failure) nil))))
        (id (apply all? (list '(1 3) odd)) t)
        (= (remove '(a b a c) 'a) '(b c))
        (= (remove '(nil a nil) nil) '(a))
        (= (remove '((a) (b) (a)) '(a)) '((b)))
        (no (remove nil 'a))
        (id (let all? (fn (x) x) (all? 'remove)) 'remove)
        (id (let remove (fn (x) x) (remove 'all?)) 'all?))""",
    'duplicates-and-prefixes': """(and
        (= (duplicates '(a b b a a c)) '(a b))
        (= (duplicates '(nil nil (a) (a))) '(nil (a)))
        (= (map '((x x) nil (y)) duplicates) '((x) nil nil))
        (id (starts-with? '((a) b) '((a))) t)
        (id (starts-with? "hello" "he") t)
        (no (starts-with? '(a) '(a b)))
        (id (apply starts-with? '(nil nil)) t)
        (id (let duplicates (fn (x) x) (duplicates 'starts-with?)) 'starts-with?)
        (id (let starts-with? (fn (x) x) (starts-with? 'duplicates)) 'duplicates))""",
    'list-predicates': """(let xs '(a b c)
        (and (id (contains? xs 'b) t) (no (contains? xs 'missing))
             (id (contains? '(nil) nil) t)
             (id (any? xs (fn (x) (if (id x 'a) xs (err 'past-match)))) t)
             (no (any? nil (fn (x) (err 'empty))))
             (= (map (list xs nil) (fn (ys) (contains? ys 'a))) '(t nil))
             (id (apply any? (list xs symbol?)) t)
             (id (apply any? (list xs bel/symbol)) t)
             (id (let contains? (fn (x) x) (contains? 'any?)) 'any?)
             (id (let any? (fn (x) x) (any? 'contains?)) 'contains?)
             (id (bel/mem 'b xs) (rest xs))
             (id (bel/some (fn (x) (id x 'b)) xs) (rest xs))))""",
    'data-first-lists': """(let xs '(a b c)
        (and (id (drop xs 0) xs) (id (drop xs 2) (bel/cddr xs))
             (no (drop xs 5)) (eif msg (drop xs -1) (id msg 'mistype) nil)
             (= (map (list xs nil) reverse) '((c b a) nil))
             (= (apply drop (list xs 1)) '(b c))
             (= (apply bel/drop (list 1 xs)) '(b c))
             (= (let drop (fn (x) x) (drop 'reverse)) 'reverse)
             (= (let reverse (fn (x) x) (reverse 'drop)) 'drop)
             (= (cut xs 2) '(b c))))""",
    'one-based-indexing': """(bel/with (xs (list (list 'a) (list 'b)) replacement (list 'new))
        (and (id (nth xs 1) (first xs))
             (id (apply nth (list xs 2)) (bel/nth 2 xs))
             (id (2 xs) (bel/cadr xs))
             (id (let nth (fn (x) x) (nth 'nth)) 'nth)
             (id (let nth (fn (x) x) (2 xs)) (bel/cadr xs))
             (eif msg (nth xs 0) (id msg 'mistype) nil)
             (id (set (bel/nth 1 xs) replacement) replacement)
             (id (first xs) replacement)
             (id (nth xs 2) (bel/cadr xs)) (id (bel/drop 1 xs) (bel/cdr xs)) (id (bel/drop 0 xs) xs)
             (eif msg (nth xs 3) (id msg 'mistype) nil)
             (eif msg (bel/drop -1 xs) (id msg 'mistype) nil)
             (id (set (nth xs 2) replacement) replacement) (id (bel/cadr xs) replacement)))""",
    'comparison-registration': """(and (id (< 0 1 2) t) (id (> 2 1 0) t)
        (<= 0 1 1 2) (>= 2 2 0) (no (< 2 1)) (int 3) (no (pint 0))
        (do (com real (fn args nil)) (no (< 1 2))))""",
    'document-shared-labels': """(bel/with (xs '(#1=(a) #1) cyc '#1=(a . #1))
        (and (id (bel/car xs) (bel/cadr xs)) (id cyc (bel/cdr cyc)) (id (bel/car cyc) 'a)
             (id '¦hello world¦ (sym "hello world"))))""",
    'numeric-aliases-and-guards': """(let n (list t t t)
        (let result (simplify (list '+ n i1))
          (let quotient (bel/cadr result)
            (xar n 'changed)
            (and (= quotient '(t t t)) (no (id quotient n))
                 (id (cddr quotient) i1) (id (bel/caddr result) i1)
                 (id (bel/cadr (simplify (list '- i1 i1))) i1)
                 (id (bel/car (simplify (list '- nil i1))) '+)
                 (let original i+
                   (set append (fn args 'replaced))
                   (id (original '(t) '(t)) 'replaced))))))""",
    'array-elements-and-subarrays': """(let a (array '(2 3) 'empty)
        (set (a 1 2) 'marked)
        (let row (a 1)
          (swap (a 1) (a 2))
          (and (id row (a 2)) (id (a 2 2) 'marked) (id (a 1 2) 'empty))))""",
    'template-defaults-and-readas': """(do
        (bel/tem point x 'default y (join 'fresh))
        (bel/with (p (make point x 'set) q (make point))
          (let restored (bel/readas 'point (list "(lit tab (x . saved))"))
            (and (id (p 'x) 'set) (id (q 'x) 'default)
                 (no (id (p 'y) (q 'y))) (id (restored 'x) 'saved)
                 (id (bel/car (restored 'y)) 'fresh)))))""",
    'withfile-and-readall': """(do (to "items.bel" (pr "a nil (b . c)"))
        (= (from "items.bel" (bel/readall)) '(a nil (b . c))))""",
    'constructors-and-markers': """(and (id (bel/car (uvar)) vmark)
        (id (bel/car (bel/car forms)) smark)
        (= (parameters '(x . rest)) '(x rest))
        (id (applyprim 'car '((working)) nil nil (list nil globe)) 'working))""",
    'table-and-sorting': """(let tab (table '((a . b)))
        (set (tab 'a) 'changed)
        (= (list (tab 'a) (tab 'absent 'default) (bel/dedup '(a a b c b))
                 (sort '(b a) (fn (x y) (id x 'a))))
           '(changed default (a b c) (a b))))""",
    'iteration': "(let xs nil (repeat 2 (push 'a xs)) (= xs '(a a)))",
    'address-atoms': """(= (bel/map nom '(cwp://example.org/path ~@/grants/foo ~runtime/example))
                         '("cwp://example.org/path" "~@/grants/foo" "~runtime/example"))""",
    'to-text': r"""(and (id to-text bel/prs)
     (id (to-text) nil)
     (id (to-text nil) nil)
     (= (to-text "a b" 42 '(a . b)) "a b42(a . b)")
     (= (apply to-text '(a " " b)) "a b")
     (= (map '(nil a "hello" -1 1/2 (a (b c)) (a . b)) to-text)
        (map '(nil a "hello" -1 1/2 (a (b c)) (a . b)) bel/prs))
     (id (let to-text (fn (x) x) (to-text 'local)) 'local)
     (id (first '(prs to-text)) 'prs))""",
    'symbol-text': r"""(and (id text-to-symbol bel/sym) (id symbol-to-text bel/nom)
     (= (symbol-to-text nil) "nil")
     (id (text-to-symbol "nil") nil)
     (not (id (text-to-symbol "") nil))
     (= (map (map '("" "a b" "café" "cwp/name") text-to-symbol) symbol-to-text)
        '("" "a b" "café" "cwp/name"))
     (id (apply text-to-symbol '("name")) 'name)
     (id (let text-to-symbol (fn (x) x) (text-to-symbol 'local)) 'local)
     (id (let symbol-to-text (fn (x) x) (symbol-to-text 'local)) 'local)
     (= '(nom sym) (list 'nom 'sym)))""",
    'definition-forms': r"""(do
      (define-function add-by (n) (function (x) (+ n x)))
      (define-macro twice (expr) `(do ,expr ,expr))
      (define-macro ignore-input (expr) 42)
      (and (= (map '(1 2 3) (add-by 2)) '(3 4 5))
           (= (let count 0 (twice (set count (+ count 1)))) 2)
           (= (ignore-input (err 'unexpected)) 42)
           (function? (add-by 1))
           (id (bel/function (function (x) x)) 'clo)
           (id (let function (fn (x) x) (function 'local)) 'local)
           (match 3 odd?)
           (= (tokens "a b") '("a" "b"))))""",
    'function-parity': r"""(and (id even? bel/even) (id odd? bel/odd)
     (= (map '(-3 -2 0 1 2 1/2) even?) '(nil t t nil t nil))
     (= (map '(-3 -2 0 1 2 1/2) odd?) '(t nil nil t nil nil))
     (= (map (list bel/car (fn (x) x) nil 'x '(a b)) function?) '(t t nil nil nil))
     (id (bel/function bel/car) 'prim)
     (id (bel/function (fn (x) x)) 'clo)
     (id (apply function? (list bel/car)) t)
     (id (let function? (fn (x) x) (function? 'local)) 'local)
     (id (let even? (fn (x) x) (even? 'local)) 'local)
     (id (let odd? (fn (x) x) (odd? 'local)) 'local))""",
    'negation': r"""(and (id not bel/no)
     (= (map '(nil t a 0 (b) (c . d)) not) '(t nil nil nil nil nil))
     (id (apply not '(nil)) t)
     (id (let not (fn (x) x) (not 'local)) 'local)
     (id (let no (fn (x) x) (not 'local)) nil)
     (id (first '(no not)) 'no)
     (let hits nil (do (not (push 'x hits)) (= hits '(x)))))""",
    'numeric-predicates': r"""(and (id number? bel/number) (id real? bel/real)
     (id integer? bel/int) (id nonnegative-integer? bel/whole)
     (= (map '(nil a -1 0 2 1/2)
             (fn (x) (list (number? x) (real? x) (integer? x) (nonnegative-integer? x))))
        '((nil nil nil nil) (nil nil nil nil) (t t t nil)
          (t t t t) (t t t t) (t t nil nil)))
     (let n (rbel/integer/from-text "9007199254740993")
       (and (number? n) (real? n) (integer? n) (nonnegative-integer? n)))
     (id (apply integer? '(1/2)) nil)
     (id (let integer? (fn (x) x) (integer? 'local)) 'local)
     (id (first '(number real int whole)) 'number))""",
    'list-shapes': r"""(and (id character? bel/char) (id pair? bel/pair) (id list? bel/proper)
             (= (map '(nil (a b) (a . b) \a "hi" a)
                     (fn (x) (list (character? x) (pair? x) (list? x))))
                '((nil nil t) (nil t t) (nil t nil) (t nil nil) (nil t t) (nil nil nil)))
             (id (apply list? (list '(a . b))) nil)
             (id (let pair? (fn (x) x) (pair? 'local)) 'local)
             (id (let list? (fn (x) x) (list? 'local)) 'local)
             (id (let character? (fn (x) x) (character? 'local)) 'local)
             (id (first '(pair proper char)) 'pair))""",
    'text-predicates': """(and (id string? bel/string) (id symbol? bel/symbol)
     (id (string? nil) t) (id (symbol? nil) t)
     (id (string? 'name) nil) (id (symbol? "name") nil)
     (id (string? '(a b)) nil) (id (symbol? '(a b)) nil)
     (= (map '(nil "a" a) string?) '(t t nil))
     (= (map '(nil "a" a) symbol?) '(t nil t))
     (id (let string? (fn (x) x) (string? 'local)) 'local)
     (id (let symbol? (fn (x) x) (symbol? 'local)) 'local)
     (id (first '(symbol string)) 'symbol))""",
    'sort-items': """(let a (list 'a 'b)
  (let b (list 'c 'd)
    (let xs (list a '(e) b)
      (let ordered (sort xs (of > bel/len))
        (let seen nil
          (and (id (first ordered) a) (id (second ordered) b)
               (no (id xs ordered)) (= xs '((a b) (e) (c d)))
               (id (sort nil <) nil)
               (= (apply sort (list '(3 1 2) >)) '(3 2 1))
               (= (apply bel/sort (list < '(3 1 2))) '(1 2 3))
               (= (sort '(3 1 2) (fn (x y) (push (list x y) seen) (< x y))) '(1 2 3))
               (= (reverse seen) '((1 3) (2 1) (2 3)))
               (id (let sort (fn (x) x) (sort 'local)) 'local)
               (id 'sort (first '(sort bel/sort)))
               (= (best > '(1 3 2)) 3)))))))""",
    'find-item': """(let hit (list 'b)
        (let xs (list 'a hit 'skipped)
          (and (id (find xs (fn (x) (if (id x 'skipped) (err 'late) (pair? x)))) hit)
               (id (find nil (fn (x) (err 'empty))) nil)
               (id (find '(a b) pair?) nil)
               (id (apply find (list xs pair?)) hit)
               (id (apply bel/find (list bel/pair xs)) hit)
               (id (let find (fn (x) x) (find 'local)) 'local)
               (= (let find (fn args 'shadow) (get 'b '((b . ok)))) '(b . ok)))))""",
    'dynamic-and-live-definitions': """(let dyn-result (dyn x nil (no t))
        (let tested (let keys nil
                      (list (get 'b '((a . one) (b . two))
                                 (fn (x y) (set keys (bel/cons x keys)) (id x y)))
                            keys))
          (let original get
            (set bel/find (fn args 'changed))
            (and dyn-result (= tested '((b . two) (b a)))
                 (id (original 'a '((a . original))) 'changed)))))""",
    'mutable-function-body': """(let original get
        (let body (cddr (cddr original))
          (bel/with (saved (bel/car body) before (original 'a '((a . found))))
            (xar body '(quote changed))
            (let after (original 'a '((a . found)))
              (xar body saved)
              (and (= before '(a . found)) (id after 'changed))))))""",
    'cycle-print-and-read': """(let x (join 'a)
        (xdr x x)
        (let q (newq)
          (print x q)
          (and (= (bel/car q) "#1=(a . #1)")
               (let y (read q)
                 (xar y 'mutated)
                 (and (id y (bel/cdr y)) (id (bel/car (bel/cdr y)) 'mutated))))))""",
    'cycle-through-car': """(let self (join nil nil)
        (xar self self)
        (let q (newq)
          (print self q)
          (and (= (bel/car q) "#1=(#1)")
               (let restored (read q)
                 (xdr restored 'tail)
                 (and (id restored (bel/car restored))
                      (id (bel/cdr (bel/car restored)) 'tail))))))""",
    'shared-tail-print-and-read': """(let shared-tail (list 'tail)
        (let q (newq)
          (print (list (join 'left shared-tail) (join 'right shared-tail)) q)
          (and (= (bel/car q) "((left . #1=(tail)) (right . #1))")
               (let restored (read q)
                 (let tail-a (bel/cdr (bel/car restored))
                   (xar tail-a 'mutated)
                   (and (id tail-a (bel/cdr (bel/cadr restored)))
                        (id (bel/cadr (bel/cadr restored)) 'mutated)))))))""",
    'shared-print-and-read': """(let leaf '(b)
        (let q (newq)
          (print (list leaf leaf) q)
          (and (= (bel/car q) "(#1=(b) #1)")
               (let ys (read q) (id (bel/car ys) (bel/cadr ys))))))""",
    'membership-comparator-order': """(let cmp (fn (a b) (and (id a 'hay) (id b 'needle)))
        (and (= (rem 'needle '(miss hay hay) cmp) '(miss))
             (= (get 'needle '((miss . no) (hay . yes)) cmp) '(hay . yes))
             (= (put 'needle 'new '((miss . no) (hay . yes)) cmp)
                '((needle . new) (miss . no)))
             (begins '(hay tail) '(needle) cmp)))""",
    'list-boundaries-and-sharing': """(let xs (list 'a 'b 'c)
        (and (id (lastcdr xs) (cddr xs))
             (id (tail [id (bel/car _) 'b] xs) (bel/cdr xs))
             (= (snap '(x y) xs '(initial)) '((initial a b) (c)))
             (= (hug '(a b c)) '((a b) (c)))
             (= (split [id _ 'b] xs) '((a) (b c)))))""",
    'queue-order-and-aliasing': """(let q (newq)
        (let alias q
          (enq 'a q) (enq 'b q)
          (and (id (deq alias) 'a) (= (bel/car q) '(b))
               (id (deq q) 'b) (no (bel/car alias)))))""",
    'generalized-place-updates': """(let xs (list 'a 'b 'a)
        (bel/pushnew 'b xs)
        (bel/pushnew 'c xs)
        (pull 'a xs)
        (let first (pop xs)
          (bel/wipe (bel/car xs))
          (and (id first 'c) (= xs '(nil)))))""",
    'rounding-boundaries': """(and (= (floor -3/2) -2) (= (ceil -3/2) -1)
        (= (round 1/2) 0) (= (round 3/2) 2)
        (= (round -1/2) 0) (= (round -3/2) -2)
        (= (mod 7 3) 1) (= (mod -7 3) 2))""",
    'unary-arithmetic': """(bel/with (two '(t t) three '(t t t) four '(t t t t))
        (and (= (i+ two three) '(t t t t t))
             (= (i- two three) '(- (t)))
             (= (i- three two) '(+ (t)))
             (= (i* two three) '(t t t t t t))
             (= (i/ '(t t t t t) two) '((t t) (t)))
             (= (i^ two three) '(t t t t t t t t))
             (= (i/ four two) '((t t) nil))))""",
    'rational-parts': """(bel/with (half '((t) (t t)) third '((t) (t t t)))
        (and (= (r+ half third) '((t t t t t) (t t t t t t)))
             (= (r- half third) '(+ (t) (t t t t t t)))
             (= (r- third half) '(- (t) (t t t t t t)))
             (= (r* half third) '((t) (t t t t t t)))
             (= (r/ half third) '((t t t) (t t)))))""",
    'signed-rational-order-and-normalization': """(let half '(+ (t) (t t))
        (let neg-half '(- (t) (t t))
          (and (= (srinv half) neg-half)
               (= (srinv srzero) srzero)
               (sr< neg-half srzero) (no (sr< srzero neg-half))
               (= (simplify '(+ (t t) (t t t t))) half)
               (= (simplify '(- nil (t t))) srzero)
               (= (buildnum (sr+ half half)) 1))))""",
    'nested-bel-virtual-dispatch': """(and
        (id (bel '(1 '(a b))) 'a)
        (id (bel '((array '(2) 'value) 1)) 'value)
        (id (bel '(let tbl (table) (set (tbl 'key) 'value) (tbl 'key))) 'value))""",
    'nested-bel-arguments-and-control': """(and
        (id (bel '((fn (x (o y 'fallback)) y) 'a)) 'fallback)
        (id (bel '((fn ((x y)) y) '(a b))) 'b)
        (id (bel '(eif e ((fn ((t x int)) x) 'bad) e nil)) 'mistype)
        (id (bel '(eif e ((fn (x) x)) e nil)) 'underargs)
        (id (bel '(eif e ((fn ((x y)) y) 'atom) e nil)) 'atom-arg)
        (id (bel '(eif e (ccc (fn (k) (k))) e nil)) 'wrong-no-args)
        (id (bel '(ccc (fn (k) (k 'escaped)))) 'escaped)
        (= (bel '(let x nil (list (catch (after (throw 'escaped) (set x 'cleanup))) x)))
           '(escaped cleanup))
        (let cell (list nil)
          (bel (list 'thread (list 'xar (list 'quote cell) (list 'quote 'done))))
          (id (bel/car cell) 'done)))""",
    'complex-arithmetic-identities': """(and
        (= (+ 2+3i -2-3i) 0)
        (= (* 2+3i 2-3i) 13)
        (= (* 2+3i (recip 2+3i)) 1)
        (= (inv 2-3i) -2+3i)
        (= (abs -3+4i) 3))""",
    'reader-errors-and-eof': """(and
        (id (read (list "") 10 'finished) 'finished)
        (id (saferead (list "(") 'bad) 'bad)
        (id (eif msg (read (list "#999")) msg nil) 'unknown-label)
        (id (eif msg (read (list "1/0")) msg nil) 'zero-denominator)
        (let cycle (read (list "#1=(a . #1)"))
          (and (id (bel/car cycle) 'a) (id (bel/cdr cycle) cycle))))""",
    'nonlocal-control-and-effects': """(let xs nil
        (and (id (catch (push 'before xs) (throw 'result) (push 'after xs)) 'result)
             (= xs '(before))
             (id (onerr 'recovered (err 'test)) 'recovered)
             (no ((only bel/car) nil))
             (id ((only bel/car) '(value)) 'value)))""",
    'conditional-macros-and-order': """(let counter 0
        (= (list (when nil (set counter 99))
                 (unless nil (set counter (+ counter 1)))
                 (do1 counter (set counter (+ counter 1)))
                 (whenlet x (+ counter 1) (set counter x))
                 (bel/awhen (+ counter 1) it) counter)
           '(nil 1 1 3 4 3)))""",
    'custom-reader-syntax': """(do
        (syn \\@ (s base share) (list 'custom-syntax share))
        (id (read (list "@")) 'custom-syntax))""",
    'macro-constructors': """(and
        (letu (x y) (and (id (bel/car x) vmark) (no (id x y))))
        (atomic (id lock t))
        (id (pcase '(a) atom 'bad pair 'good 'bad) 'good))""",
    'virtual-function-registration': """(do
        (vir audit-probe (f args) (list 'quote (bel/caddr f)))
        (let object (list 'lit 'audit-probe 'found)
          (id (object) 'found)))""",
    'custom-location-registration': """(do
        (def audit-cell (x) (bel/car x))
        (loc (is audit-cell) (f args a s r m)
          (mev (bel/cdr s) (bel/cons (list (bel/car args) 'a) r) m))
        (let x (list 'before)
          (set (audit-cell x) 'after)
          (id (bel/car x) 'after)))""",
    'factorization-and-signed-division': """(and
        (= (factor '(t t t t t t)) '((t t) (t t t)))
        (= (common '((t t) (t t) (t t t)) '((t t) (t t t) (t t t)))
           '((t t) (t t t)))
        (= (srrecip '(+ (t) (t t))) '(+ (t t) (t)))
        (id (eif problem (srrecip srzero) problem nil) 'mistype)
        (= (buildnum (sr- '(+ (t) (t t)) '(- (t) (t t)))) 1))""",
    'raw-complex-operations': """(bel/with (zero srzero one srone)
        (and (= (c+ (list one zero) (list zero one)) (list one one))
             (= (c* (list one zero) (list zero one)) (list zero one))))""",
    'function-composition-and-wait': """(and
        (= (((combine +) bel/car bel/cadr) '(2 3)) 5)
        (= (gets 'needle '((a . skip) (b . needle))) '(b . needle))
        (let xs '(nil nil found)
          (and (id (wait (fn () (pop xs))) 'found) (no xs))))""",
    'reader-helpers': """(and (= (parset "x|y" i10) '(t x y))
        (id (eif problem (parset "x|y|z" i10) problem nil) 'multiple-bars)
        (= (parseslist '("a" "." "b") i10) '(a b))
        (= (bqexpair '(a . b) 0) '((quote (a . b)) nil))
        (= (bqthru '(quote a) 0 'quote) '((quote (quote a)) nil))
        (= (rdwrap (list "a") 'quote i10 nil) '((quote a) nil))
        (= (rddot (list " b)") \\) i10 nil '(a)) '((a . b) nil))
        (let cell (join nil nil)
          (let result (rdtarget (list "(a . #1)") i10 "1" cell nil)
            (and (id (bel/car result) cell) (id (bel/cdr cell) cell)))))""",
    'random-bounds': """(and (= (clog2 9) 4)
        (= (bel/^w 7 0) 1) (= (bel/^w 2 4) 16)
        (id (eif problem (bel/^w 2 -1) problem nil) 'mistype)
        (all [and (int _) (<= 0 _) (< _ 8)] (nof 10 (rand 8)))
        (all [and (int _) (<= 0 _) (< _ 16)] (nof 10 (randlen 4))))""",
    'table-removal-and-prn': """(let tbl (table '((a . 1) (b . 2)))
        (bel/tabrem tbl 'a)
        (let q (newq)
          (let result (bind outs q (prn 'a 'b))
            (and (no (tbl 'a)) (= (tbl 'b) 2)
                 (id result 'b) (= (bel/car q) (list \\a \\sp \\b \\sp \\lf))))))""",
    'direct-library-helpers': """(and
        (list< "ab" "ac")
        (let a (array '(2) 'x) (id (aref a 2) 'x))
        (= ((yc (fn (recur) (fn (xs) (if xs (bel/cons (bel/car xs) (recur (bel/cdr xs))))))) '(a b))
           '(a b))
        (do (bel/tem audit-item a 1 b 2)
            (let value (inst 'audit-item '((b . 7)))
              (= (list (value 'a) (value 'b)) '(1 7)))))""",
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
    checks['queue-' + name] = f"""(bel/with (value {expression} q (newq))
        (print value q)
        (and (= (bel/car q) {bel_string(printed)})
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
