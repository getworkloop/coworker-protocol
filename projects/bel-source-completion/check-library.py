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
        (bel/form uneval ((value) env s r m) (bel/mev s (bel/cons value r) m))
        (and (bel/id (uneval an-unbound-operand) 'an-unbound-operand)
             (bel/id (dyn x 'a (do (set x 'b) x)) 'b)
             (bel/id (dyn rbel/outer 'kept (dyn x 'middle (do (set x rbel/outer) x))) 'kept)
             (let alias do (bel/id (alias 'ignored 'kept) 'kept))
             (let do (bel/macro args (list 'quote x))
               (bel/id (dyn x 'rebound (do)) 'rebound))))""",
    'mutated-do-observes-dynamic-bindings': """(let saved do
        (set x 'fallback)
        (let slot (bel/cddr (bel/cddr (bel/caddr saved)))
          (let original (bel/car slot)
            (bel/with (probe (fn () (dyn x 'changed (saved)))
                   restore (fn (value)
                             ((fn (ignored) (bel/id value 'changed)) (bel/xar slot original))))
              ((fn (ignored) (restore (probe))) (bel/xar slot '(list 'quote x)))))))""",
    'replaced-do-helper-observes-dynamic-bindings': """(let saved do
        (set x 'global)
        (rbel/set-unsafe bel/reduce (fn args (list 'quote x)))
        (bel/id (dyn x 'dynamic (saved 'a 'b)) 'dynamic))""",
    'mutated-do-helper-observes-dynamic-bindings': """(let saved do
        (set x 'global)
        (let slot (bel/cddr (bel/cddr bel/reduce))
          (let original (bel/car slot)
            (bel/with (probe (fn () (dyn x 'dynamic (saved 'a 'b)))
                   check (fn (ignored value) (bel/id value 'dynamic)))
              (let restore (fn (value) (check (bel/xar slot original) value))
                (let invoke (fn (ignored) (restore (probe)))
                  (invoke (bel/xar slot '(list 'quote x)))))))))""",
    'dynamic-do-callback-observes-dynamic-bindings': """(let callback (fn (left right) (list 'quote y))
        (set y 'global)
        (let saved do
          (bel/id (dyn f callback (dyn y 'dynamic (saved 'a 'b))) 'dynamic)))""",
    'do-observes-a-registered-fn-form': """(bel/with
        (saved do registry (get 'bel/forms globe bel/id)
         reducer (fn args (list 'quote (bel/car args)))
         handler (fn (operands env stack results machine)
                   (bel/mev stack (bel/cons (bel/cdr (bel/binding 'y stack)) results) machine)))
        (let original (bel/cdr registry)
          (let check (fn (value ignored) (bel/id value 'dynamic))
            (let probe (fn (ignored)
                         (check (dyn bel/reduce reducer (dyn y 'dynamic (saved 'a 'b)))
                                (bel/xdr registry original)))
              (probe (bel/xdr registry (bel/cons (bel/cons 'fn handler) original)))))))""",
    'fn-captures-caller-and-observes-helpers': """(and
        (let scope 'captured (bel/id ((fn () scope)) 'captured))
        (let list 'captured (bel/id ((fn () list)) 'captured))
        (let maker fn
          (rbel/set-unsafe bquote (bel/macro ignored (list 'quote (list 'quote 'changed))))
          (bel/id (maker () 'original) 'changed)))""",
    'fn-observes-mutated-transformer-helper': """(let maker fn
        (let helper (fn ignored (list 'quote (list 'quote 'mutated)))
          (bel/xar (bel/cddr bquote) helper)
          (bel/id (maker () 'original) 'mutated)))""",
    'public-aif-and-sigerr': """(and
        (bel/eif message (bel/sigerr 'sample nil nil (list nil globe)) (bel/id message 'no-err) nil)
        (let handler (fn (m) (list 'handled m))
          (let s (list (list (list bel/smark 'bind (bel/cons 'err handler)) nil))
            (= (bel/sigerr 'payload s nil (list nil globe)) '(handled payload))))
        (let original bel/aif
          (rbel/set-unsafe iflet (bel/macro args (list 'quote 'changed)))
          (bel/id (original nil nil) 'changed)))""",
    'all-and-remove': """(and
        (bel/id (all? nil (fn (x) (bel/err 'empty))) t)
        (bel/id (all? '(a b) (fn (x) x)) t)
        (bel/no (all? '(nil a) (fn (x) (if x (bel/err 'past-failure) nil))))
        (bel/id (apply all? (list '(1 3) bel/odd)) t)
        (= (remove '(a b a c) 'a) '(b c))
        (= (remove '(nil a nil) nil) '(a))
        (= (remove '((a) (b) (a)) '(a)) '((b)))
        (bel/no (remove nil 'a))
        (bel/id (let all? (fn (x) x) (all? 'remove)) 'remove)
        (bel/id (let remove (fn (x) x) (remove 'all?)) 'all?))""",
    'duplicates-and-prefixes': """(and
        (= (duplicates '(a b b a a c)) '(a b))
        (= (duplicates '(nil nil (a) (a))) '(nil (a)))
        (= (map '((x x) nil (y)) duplicates) '((x) nil nil))
        (bel/id (starts-with? '((a) b) '((a))) t)
        (bel/id (starts-with? "hello" "he") t)
        (bel/no (starts-with? '(a) '(a b)))
        (bel/id (apply starts-with? '(nil nil)) t)
        (bel/id (let duplicates (fn (x) x) (duplicates 'starts-with?)) 'starts-with?)
        (bel/id (let starts-with? (fn (x) x) (starts-with? 'duplicates)) 'duplicates))""",
    'list-predicates': """(let xs '(a b c)
        (and (bel/id (contains? xs 'b) t) (bel/no (contains? xs 'missing))
             (bel/id (contains? '(nil) nil) t)
             (bel/id (any? xs (fn (x) (if (bel/id x 'a) xs (bel/err 'past-match)))) t)
             (bel/no (any? nil (fn (x) (bel/err 'empty))))
             (= (map (list xs nil) (fn (ys) (contains? ys 'a))) '(t nil))
             (bel/id (apply any? (list xs symbol?)) t)
             (bel/id (apply any? (list xs bel/symbol)) t)
             (bel/id (let contains? (fn (x) x) (contains? 'any?)) 'any?)
             (bel/id (let any? (fn (x) x) (any? 'contains?)) 'contains?)
             (bel/id (bel/mem 'b xs) (rest xs))
             (bel/id (bel/some (fn (x) (bel/id x 'b)) xs) (rest xs))))""",
    'data-first-lists': """(let xs '(a b c)
        (and (bel/id (drop xs 0) xs) (bel/id (drop xs 2) (bel/cddr xs))
             (bel/no (drop xs 5)) (bel/eif msg (drop xs -1) (bel/id msg 'mistype) nil)
             (= (map (list xs nil) reverse) '((c b a) nil))
             (= (apply drop (list xs 1)) '(b c))
             (= (apply bel/drop (list 1 xs)) '(b c))
             (= (let drop (fn (x) x) (drop 'reverse)) 'reverse)
             (= (let reverse (fn (x) x) (reverse 'drop)) 'drop)
             (= (bel/cut xs 2) '(b c))))""",
    'one-based-indexing': """(bel/with (xs (list (list 'a) (list 'b)) replacement (list 'new))
        (and (bel/id (nth xs 1) (first xs))
             (bel/id (apply nth (list xs 2)) (bel/nth 2 xs))
             (bel/id (2 xs) (bel/cadr xs))
             (bel/id (let nth (fn (x) x) (nth 'nth)) 'nth)
             (bel/id (let nth (fn (x) x) (2 xs)) (bel/cadr xs))
             (bel/eif msg (nth xs 0) (bel/id msg 'mistype) nil)
             (bel/id (set (bel/nth 1 xs) replacement) replacement)
             (bel/id (first xs) replacement)
             (bel/id (nth xs 2) (bel/cadr xs)) (bel/id (bel/drop 1 xs) (bel/cdr xs)) (bel/id (bel/drop 0 xs) xs)
             (bel/eif msg (nth xs 3) (bel/id msg 'mistype) nil)
             (bel/eif msg (bel/drop -1 xs) (bel/id msg 'mistype) nil)
             (bel/id (set (nth xs 2) replacement) replacement) (bel/id (bel/cadr xs) replacement)))""",
    'comparison-registration': """(and (bel/id (< 0 1 2) t) (bel/id (> 2 1 0) t)
        (<= 0 1 1 2) (>= 2 2 0) (bel/no (< 2 1)) (bel/int 3) (bel/no (bel/pint 0))
        (do (bel/com bel/real (fn args nil)) (bel/no (< 1 2))))""",
    'document-shared-labels': """(bel/with (xs '(#1=(a) #1) cyc '#1=(a . #1))
        (and (bel/id (bel/car xs) (bel/cadr xs)) (bel/id cyc (bel/cdr cyc)) (bel/id (bel/car cyc) 'a)
             (bel/id '¦hello world¦ (bel/sym "hello world"))))""",
    'numeric-aliases-and-guards': """(let n (list t t t)
        (let result (bel/simplify (list '+ n bel/i1))
          (let quotient (bel/cadr result)
            (bel/xar n 'changed)
            (and (= quotient '(t t t)) (bel/no (bel/id quotient n))
                 (bel/id (bel/cddr quotient) bel/i1) (bel/id (bel/caddr result) bel/i1)
                 (bel/id (bel/cadr (bel/simplify (list '- bel/i1 bel/i1))) bel/i1)
                 (bel/id (bel/car (bel/simplify (list '- nil bel/i1))) '+)
                 (let original bel/i+
                   (set append (fn args 'replaced))
                   (bel/id (original '(t) '(t)) 'replaced))))))""",
    'array-elements-and-subarrays': """(let a (bel/array '(2 3) 'empty)
        (set (a 1 2) 'marked)
        (let row (a 1)
          (bel/swap (a 1) (a 2))
          (and (bel/id row (a 2)) (bel/id (a 2 2) 'marked) (bel/id (a 1 2) 'empty))))""",
    'template-defaults-and-readas': """(do
        (bel/tem point x 'default y (bel/join 'fresh))
        (bel/with (p (bel/make point x 'set) q (bel/make point))
          (let restored (bel/readas 'point (list "(lit tab (x . saved))"))
            (and (bel/id (p 'x) 'set) (bel/id (q 'x) 'default)
                 (bel/no (bel/id (p 'y) (q 'y))) (bel/id (restored 'x) 'saved)
                 (bel/id (bel/car (restored 'y)) 'fresh)))))""",
    'withfile-and-readall': """(do (bel/to "items.bel" (bel/pr "a nil (b . c)"))
        (= (bel/from "items.bel" (bel/readall)) '(a nil (b . c))))""",
    'constructors-and-markers': """(and (bel/id (bel/car (bel/uvar)) bel/vmark)
        (bel/id (bel/car (bel/car bel/forms)) bel/smark)
        (= (bel/parameters '(x . rest)) '(x rest))
        (bel/id (bel/applyprim 'car '((working)) nil nil (list nil globe)) 'working))""",
    'table-and-sorting': """(let tab (bel/table '((a . b)))
        (set (tab 'a) 'changed)
        (= (list (tab 'a) (tab 'absent 'default) (bel/dedup '(a a b c b))
                 (sort '(b a) (fn (x y) (bel/id x 'a))))
           '(changed default (a b c) (a b))))""",
    'iteration': "(let xs nil (repeat 2 (bel/push 'a xs)) (= xs '(a a)))",
    'address-atoms': """(= (bel/map bel/nom '(cwp://example.org/path ~@/grants/foo ~runtime/example))
                         '("cwp://example.org/path" "~@/grants/foo" "~runtime/example"))""",
    'to-text': r"""(and (bel/id to-text bel/prs)
     (bel/id (to-text) nil)
     (bel/id (to-text nil) nil)
     (= (to-text "a b" 42 '(a . b)) "a b42(a . b)")
     (= (apply to-text '(a " " b)) "a b")
     (= (map '(nil a "hello" -1 1/2 (a (b c)) (a . b)) to-text)
        (map '(nil a "hello" -1 1/2 (a (b c)) (a . b)) bel/prs))
     (bel/id (let to-text (fn (x) x) (to-text 'local)) 'local)
     (bel/id (first '(prs to-text)) 'prs))""",
    'symbol-text': r"""(and (bel/id text-to-symbol bel/sym) (bel/id symbol-to-text bel/nom)
     (= (symbol-to-text nil) "nil")
     (bel/id (text-to-symbol "nil") nil)
     (not (bel/id (text-to-symbol "") nil))
     (= (map (map '("" "a b" "café" "cwp/name") text-to-symbol) symbol-to-text)
        '("" "a b" "café" "cwp/name"))
     (bel/id (apply text-to-symbol '("name")) 'name)
     (bel/id (let text-to-symbol (fn (x) x) (text-to-symbol 'local)) 'local)
     (bel/id (let symbol-to-text (fn (x) x) (symbol-to-text 'local)) 'local)
     (= '(nom sym) (list 'nom 'sym)))""",
    'definition-forms': r"""(do
      (define-function add-by (n) (function (x) (+ n x)))
      (define-macro twice (expr) `(do ,expr ,expr))
      (define-macro ignore-input (expr) 42)
      (and (= (map '(1 2 3) (add-by 2)) '(3 4 5))
           (= (let count 0 (twice (set count (+ count 1)))) 2)
           (= (ignore-input (bel/err 'unexpected)) 42)
           (function? (add-by 1))
           (bel/id (bel/function (function (x) x)) 'clo)
           (bel/id (let function (fn (x) x) (function 'local)) 'local)
           (bel/match 3 odd?)
           (= (bel/tokens "a b") '("a" "b"))))""",
    'function-parity': r"""(and (bel/id even? bel/even) (bel/id odd? bel/odd)
     (= (map '(-3 -2 0 1 2 1/2) even?) '(nil t t nil t nil))
     (= (map '(-3 -2 0 1 2 1/2) odd?) '(t nil nil t nil nil))
     (= (map (list bel/car (fn (x) x) nil 'x '(a b)) function?) '(t t nil nil nil))
     (bel/id (bel/function bel/car) 'prim)
     (bel/id (bel/function (fn (x) x)) 'clo)
     (bel/id (apply function? (list bel/car)) t)
     (bel/id (let function? (fn (x) x) (function? 'local)) 'local)
     (bel/id (let even? (fn (x) x) (even? 'local)) 'local)
     (bel/id (let odd? (fn (x) x) (odd? 'local)) 'local))""",
    'negation': r"""(and (bel/id not bel/no)
     (= (map '(nil t a 0 (b) (c . d)) not) '(t nil nil nil nil nil))
     (bel/id (apply not '(nil)) t)
     (bel/id (let not (fn (x) x) (not 'local)) 'local)
     (bel/id (let no (fn (x) x) (not 'local)) nil)
     (bel/id (first '(no not)) 'no)
     (let hits nil (do (not (bel/push 'x hits)) (= hits '(x)))))""",
    'numeric-predicates': r"""(and (bel/id number? bel/number) (bel/id real? bel/real)
     (bel/id integer? bel/int) (bel/id nonnegative-integer? bel/whole)
     (= (map '(nil a -1 0 2 1/2)
             (fn (x) (list (number? x) (real? x) (integer? x) (nonnegative-integer? x))))
        '((nil nil nil nil) (nil nil nil nil) (t t t nil)
          (t t t t) (t t t t) (t t nil nil)))
     (let n (rbel/integer/from-text "9007199254740993")
       (and (number? n) (real? n) (integer? n) (nonnegative-integer? n)))
     (bel/id (apply integer? '(1/2)) nil)
     (bel/id (let integer? (fn (x) x) (integer? 'local)) 'local)
     (bel/id (first '(number real int whole)) 'number))""",
    'list-shapes': r"""(and (bel/id character? bel/char) (bel/id pair? bel/pair) (bel/id list? bel/proper)
             (= (map '(nil (a b) (a . b) \a "hi" a)
                     (fn (x) (list (character? x) (pair? x) (list? x))))
                '((nil nil t) (nil t t) (nil t nil) (t nil nil) (nil t t) (nil nil nil)))
             (bel/id (apply list? (list '(a . b))) nil)
             (bel/id (let pair? (fn (x) x) (pair? 'local)) 'local)
             (bel/id (let list? (fn (x) x) (list? 'local)) 'local)
             (bel/id (let character? (fn (x) x) (character? 'local)) 'local)
             (bel/id (first '(pair proper char)) 'pair))""",
    'text-predicates': """(and (bel/id string? bel/string) (bel/id symbol? bel/symbol)
     (bel/id (string? nil) t) (bel/id (symbol? nil) t)
     (bel/id (string? 'name) nil) (bel/id (symbol? "name") nil)
     (bel/id (string? '(a b)) nil) (bel/id (symbol? '(a b)) nil)
     (= (map '(nil "a" a) string?) '(t t nil))
     (= (map '(nil "a" a) symbol?) '(t nil t))
     (bel/id (let string? (fn (x) x) (string? 'local)) 'local)
     (bel/id (let symbol? (fn (x) x) (symbol? 'local)) 'local)
     (bel/id (first '(symbol string)) 'symbol))""",
    'sort-items': """(let a (list 'a 'b)
  (let b (list 'c 'd)
    (let xs (list a '(e) b)
      (let ordered (sort xs (bel/of > bel/len))
        (let seen nil
          (and (bel/id (first ordered) a) (bel/id (second ordered) b)
               (bel/no (bel/id xs ordered)) (= xs '((a b) (e) (c d)))
               (bel/id (sort nil <) nil)
               (= (apply sort (list '(3 1 2) >)) '(3 2 1))
               (= (apply bel/sort (list < '(3 1 2))) '(1 2 3))
               (= (sort '(3 1 2) (fn (x y) (bel/push (list x y) seen) (< x y))) '(1 2 3))
               (= (reverse seen) '((1 3) (2 1) (2 3)))
               (bel/id (let sort (fn (x) x) (sort 'local)) 'local)
               (bel/id 'sort (first '(sort bel/sort)))
               (= (bel/best > '(1 3 2)) 3)))))))""",
    'find-item': """(let hit (list 'b)
        (let xs (list 'a hit 'skipped)
          (and (bel/id (find xs (fn (x) (if (bel/id x 'skipped) (bel/err 'late) (pair? x)))) hit)
               (bel/id (find nil (fn (x) (bel/err 'empty))) nil)
               (bel/id (find '(a b) pair?) nil)
               (bel/id (apply find (list xs pair?)) hit)
               (bel/id (apply bel/find (list bel/pair xs)) hit)
               (bel/id (let find (fn (x) x) (find 'local)) 'local)
               (= (let find (fn args 'shadow) (get 'b '((b . ok)))) '(b . ok)))))""",
    'dynamic-and-live-definitions': """(let dyn-result (dyn x nil (bel/no t))
        (let tested (let keys nil
                      (list (get 'b '((a . one) (b . two))
                                 (fn (x y) (set keys (bel/cons x keys)) (bel/id x y)))
                            keys))
          (let original get
            (set bel/find (fn args 'changed))
            (and dyn-result (= tested '((b . two) (b a)))
                 (bel/id (original 'a '((a . original))) 'changed)))))""",
    'mutable-function-body': """(let original get
        (let body (bel/cddr (bel/cddr original))
          (bel/with (saved (bel/car body) before (original 'a '((a . found))))
            (bel/xar body '(quote changed))
            (let after (original 'a '((a . found)))
              (bel/xar body saved)
              (and (= before '(a . found)) (bel/id after 'changed))))))""",
    'cycle-print-and-read': """(let x (bel/join 'a)
        (bel/xdr x x)
        (let q (bel/newq)
          (bel/print x q)
          (and (= (bel/car q) "#1=(a . #1)")
               (let y (bel/read q)
                 (bel/xar y 'mutated)
                 (and (bel/id y (bel/cdr y)) (bel/id (bel/car (bel/cdr y)) 'mutated))))))""",
    'cycle-through-car': """(let self (bel/join nil nil)
        (bel/xar self self)
        (let q (bel/newq)
          (bel/print self q)
          (and (= (bel/car q) "#1=(#1)")
               (let restored (bel/read q)
                 (bel/xdr restored 'tail)
                 (and (bel/id restored (bel/car restored))
                      (bel/id (bel/cdr (bel/car restored)) 'tail))))))""",
    'shared-tail-print-and-read': """(let shared-tail (list 'tail)
        (let q (bel/newq)
          (bel/print (list (bel/join 'left shared-tail) (bel/join 'right shared-tail)) q)
          (and (= (bel/car q) "((left . #1=(tail)) (right . #1))")
               (let restored (bel/read q)
                 (let tail-a (bel/cdr (bel/car restored))
                   (bel/xar tail-a 'mutated)
                   (and (bel/id tail-a (bel/cdr (bel/cadr restored)))
                        (bel/id (bel/cadr (bel/cadr restored)) 'mutated)))))))""",
    'shared-print-and-read': """(let leaf '(b)
        (let q (bel/newq)
          (bel/print (list leaf leaf) q)
          (and (= (bel/car q) "(#1=(b) #1)")
               (let ys (bel/read q) (bel/id (bel/car ys) (bel/cadr ys))))))""",
    'membership-comparator-order': """(let cmp (fn (a b) (and (bel/id a 'hay) (bel/id b 'needle)))
        (and (= (bel/rem 'needle '(miss hay hay) cmp) '(miss))
             (= (get 'needle '((miss . no) (hay . yes)) cmp) '(hay . yes))
             (= (put 'needle 'new '((miss . no) (hay . yes)) cmp)
                '((needle . new) (miss . no)))
             (bel/begins '(hay tail) '(needle) cmp)))""",
    'list-boundaries-and-sharing': """(let xs (list 'a 'b 'c)
        (and (bel/id (bel/lastcdr xs) (bel/cddr xs))
             (bel/id (bel/tail [bel/id (bel/car _) 'b] xs) (bel/cdr xs))
             (= (bel/snap '(x y) xs '(initial)) '((initial a b) (c)))
             (= (bel/hug '(a b c)) '((a b) (c)))
             (= (bel/split [bel/id _ 'b] xs) '((a) (b c)))))""",
    'queue-order-and-aliasing': """(let q (bel/newq)
        (let alias q
          (bel/enq 'a q) (bel/enq 'b q)
          (and (bel/id (bel/deq alias) 'a) (= (bel/car q) '(b))
               (bel/id (bel/deq q) 'b) (bel/no (bel/car alias)))))""",
    'generalized-place-updates': """(let xs (list 'a 'b 'a)
        (bel/pushnew 'b xs)
        (bel/pushnew 'c xs)
        (bel/pull 'a xs)
        (let first (bel/pop xs)
          (bel/wipe (bel/car xs))
          (and (bel/id first 'c) (= xs '(nil)))))""",
    'rounding-boundaries': """(and (= (floor -3/2) -2) (= (ceil -3/2) -1)
        (= (round 1/2) 0) (= (round 3/2) 2)
        (= (round -1/2) 0) (= (round -3/2) -2)
        (= (mod 7 3) 1) (= (mod -7 3) 2))""",
    'unary-arithmetic': """(bel/with (two '(t t) three '(t t t) four '(t t t t))
        (and (= (bel/i+ two three) '(t t t t t))
             (= (bel/i- two three) '(- (t)))
             (= (bel/i- three two) '(+ (t)))
             (= (bel/i* two three) '(t t t t t t))
             (= (bel/i/ '(t t t t t) two) '((t t) (t)))
             (= (bel/i^ two three) '(t t t t t t t t))
             (= (bel/i/ four two) '((t t) nil))))""",
    'rational-parts': """(bel/with (half '((t) (t t)) third '((t) (t t t)))
        (and (= (bel/r+ half third) '((t t t t t) (t t t t t t)))
             (= (bel/r- half third) '(+ (t) (t t t t t t)))
             (= (bel/r- third half) '(- (t) (t t t t t t)))
             (= (bel/r* half third) '((t) (t t t t t t)))
             (= (bel/r/ half third) '((t t t) (t t)))))""",
    'signed-rational-order-and-normalization': """(let half '(+ (t) (t t))
        (let neg-half '(- (t) (t t))
          (and (= (bel/srinv half) neg-half)
               (= (bel/srinv bel/srzero) bel/srzero)
               (bel/sr< neg-half bel/srzero) (bel/no (bel/sr< bel/srzero neg-half))
               (= (bel/simplify '(+ (t t) (t t t t))) half)
               (= (bel/simplify '(- nil (t t))) bel/srzero)
               (= (bel/buildnum (bel/sr+ half half)) 1))))""",
    'nested-bel-virtual-dispatch': """(and
        (bel/id (bel/bel '(1 '(a b))) 'a)
        (bel/id (bel/bel '((bel/array '(2) 'value) 1)) 'value)
        (bel/id (bel/bel '(let tbl (bel/table) (set (tbl 'key) 'value) (tbl 'key))) 'value))""",
    'nested-bel-arguments-and-control': """(and
        (bel/id (bel/bel '((fn (x (o y 'fallback)) y) 'a)) 'fallback)
        (bel/id (bel/bel '((fn ((x y)) y) '(a b))) 'b)
        (bel/id (bel/bel '(bel/eif e ((fn ((t x bel/int)) x) 'bad) e nil)) 'mistype)
        (bel/id (bel/bel '(bel/eif e ((fn (x) x)) e nil)) 'underargs)
        (bel/id (bel/bel '(bel/eif e ((fn ((x y)) y) 'atom) e nil)) 'atom-arg)
        (bel/id (bel/bel '(bel/eif e (ccc (fn (k) (k))) e nil)) 'wrong-no-args)
        (bel/id (bel/bel '(ccc (fn (k) (k 'escaped)))) 'escaped)
        (= (bel/bel '(let x nil (list (bel/catch (after (throw 'escaped) (set x 'cleanup))) x)))
           '(escaped cleanup))
        (let cell (list nil)
          (bel/bel (list 'thread (list 'bel/xar (list 'quote cell) (list 'quote 'done))))
          (bel/id (bel/car cell) 'done)))""",
    'complex-arithmetic-identities': """(and
        (= (+ 2+3i -2-3i) 0)
        (= (* 2+3i 2-3i) 13)
        (= (* 2+3i (bel/recip 2+3i)) 1)
        (= (bel/inv 2-3i) -2+3i)
        (= (abs -3+4i) 3))""",
    'reader-errors-and-eof': """(and
        (bel/id (bel/read (list "") 10 'finished) 'finished)
        (bel/id (bel/saferead (list "(") 'bad) 'bad)
        (bel/id (bel/eif msg (bel/read (list "#999")) msg nil) 'unknown-label)
        (bel/id (bel/eif msg (bel/read (list "1/0")) msg nil) 'zero-denominator)
        (let cycle (bel/read (list "#1=(a . #1)"))
          (and (bel/id (bel/car cycle) 'a) (bel/id (bel/cdr cycle) cycle))))""",
    'nonlocal-control-and-effects': """(let xs nil
        (and (bel/id (bel/catch (bel/push 'before xs) (throw 'result) (bel/push 'after xs)) 'result)
             (= xs '(before))
             (bel/id (bel/onerr 'recovered (bel/err 'test)) 'recovered)
             (bel/no ((bel/only bel/car) nil))
             (bel/id ((bel/only bel/car) '(value)) 'value)))""",
    'conditional-macros-and-order': """(let counter 0
        (= (list (when nil (set counter 99))
                 (unless nil (set counter (+ counter 1)))
                 (bel/do1 counter (set counter (+ counter 1)))
                 (whenlet x (+ counter 1) (set counter x))
                 (bel/awhen (+ counter 1) it) counter)
           '(nil 1 1 3 4 3)))""",
    'custom-reader-syntax': """(do
        (bel/syn \\@ (s base share) (list 'custom-syntax share))
        (bel/id (bel/read (list "@")) 'custom-syntax))""",
    'macro-constructors': """(and
        (bel/letu (x y) (and (bel/id (bel/car x) bel/vmark) (bel/no (bel/id x y))))
        (bel/atomic (bel/id lock t))
        (bel/id (bel/pcase '(a) bel/atom 'bad bel/pair 'good 'bad) 'good))""",
    'virtual-function-registration': """(do
        (bel/vir audit-probe (f args) (list 'quote (bel/caddr f)))
        (let object (list 'lit 'audit-probe 'found)
          (bel/id (object) 'found)))""",
    'custom-location-registration': """(do
        (def audit-cell (x) (bel/car x))
        (bel/loc (bel/is audit-cell) (f args a s r m)
          (bel/mev (bel/cdr s) (bel/cons (list (bel/car args) 'a) r) m))
        (let x (list 'before)
          (set (audit-cell x) 'after)
          (bel/id (bel/car x) 'after)))""",
    'factorization-and-signed-division': """(and
        (= (bel/factor '(t t t t t t)) '((t t) (t t t)))
        (= (bel/common '((t t) (t t) (t t t)) '((t t) (t t t) (t t t)))
           '((t t) (t t t)))
        (= (bel/srrecip '(+ (t) (t t))) '(+ (t t) (t)))
        (bel/id (bel/eif problem (bel/srrecip bel/srzero) problem nil) 'mistype)
        (= (bel/buildnum (bel/sr- '(+ (t) (t t)) '(- (t) (t t)))) 1))""",
    'raw-complex-operations': """(bel/with (zero bel/srzero one bel/srone)
        (and (= (bel/c+ (list one zero) (list zero one)) (list one one))
             (= (bel/c* (list one zero) (list zero one)) (list zero one))))""",
    'function-composition-and-wait': """(and
        (= (((bel/combine +) bel/car bel/cadr) '(2 3)) 5)
        (= (bel/gets 'needle '((a . skip) (b . needle))) '(b . needle))
        (let xs '(nil nil found)
          (and (bel/id (bel/wait (fn () (bel/pop xs))) 'found) (bel/no xs))))""",
    'reader-helpers': """(and (= (bel/parset "x|y" bel/i10) '(t x y))
        (bel/id (bel/eif problem (bel/parset "x|y|z" bel/i10) problem nil) 'multiple-bars)
        (= (bel/parseslist '("a" "." "b") bel/i10) '(a b))
        (= (bel/bqexpair '(a . b) 0) '((quote (a . b)) nil))
        (= (bel/bqthru '(quote a) 0 'quote) '((quote (quote a)) nil))
        (= (bel/rdwrap (list "a") 'quote bel/i10 nil) '((quote a) nil))
        (= (bel/rddot (list " b)") \\) bel/i10 nil '(a)) '((a . b) nil))
        (let cell (bel/join nil nil)
          (let result (bel/rdtarget (list "(a . #1)") bel/i10 "1" cell nil)
            (and (bel/id (bel/car result) cell) (bel/id (bel/cdr cell) cell)))))""",
    'random-bounds': """(and (= (bel/clog2 9) 4)
        (= (bel/^w 7 0) 1) (= (bel/^w 2 4) 16)
        (bel/id (bel/eif problem (bel/^w 2 -1) problem nil) 'mistype)
        (bel/all [and (bel/int _) (<= 0 _) (< _ 8)] (bel/nof 10 (bel/rand 8)))
        (bel/all [and (bel/int _) (<= 0 _) (< _ 16)] (bel/nof 10 (bel/randlen 4))))""",
    'table-removal-and-prn': """(let tbl (bel/table '((a . 1) (b . 2)))
        (bel/tabrem tbl 'a)
        (let q (bel/newq)
          (let result (bel/bind bel/outs q (bel/prn 'a 'b))
            (and (bel/no (tbl 'a)) (= (tbl 'b) 2)
                 (bel/id result 'b) (= (bel/car q) (list \\a \\sp \\b \\sp \\lf))))))""",
    'direct-library-helpers': """(and
        (bel/list< "ab" "ac")
        (let a (bel/array '(2) 'x) (bel/id (bel/aref a 2) 'x))
        (= ((bel/yc (fn (recur) (fn (xs) (if xs (bel/cons (bel/car xs) (recur (bel/cdr xs))))))) '(a b))
           '(a b))
        (do (bel/tem audit-item a 1 b 2)
            (let value (bel/inst 'audit-item '((b . 7)))
              (= (list (value 'a) (value 'b)) '(1 7)))))""",
}
def bel_string(text):
    return '"' + text.replace('\\', '\\\\').replace('"', '\\"') + '"'


for name, expression, printed in [
    ('empty', 'nil', 'nil'),
    ('character-space', r'\sp', '\\ '),
    ('character-lf', r'\lf', '\\\n'),
    ('escaped-symbol', '(bel/sym ' + bel_string('a b¦c\\d') + ')', '¦a b\\¦c\\\\d¦'),
    ('quoted-string', bel_string('a"b\\c'), bel_string('a"b\\c')),
    ('proper-list', "'(a b)", '(a b)'),
    ('dotted-list', "'(a . b)", '(a . b)'),
    ('negative-rational', '-3/2', '-3/2'),
    ('decimal', '0.5', '1/2'),
    ('complex', '-2+3i', '-2+3i'),
]:
    checks['queue-' + name] = f"""(bel/with (value {expression} q (bel/newq))
        (bel/print value q)
        (and (= (bel/car q) {bel_string(printed)})
             (= (bel/read q) value)))"""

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
                        f'(set verified (if result (bel/cls (bel/ops "{marker.name}" (quote out))) (bel/err (quote failed))))\n')
        try:
            proc = subprocess.run([*cmd, path.name], cwd=directory,
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=timeout)
        except subprocess.TimeoutExpired:
            raise SystemExit(f'{name} timed out after {timeout:g}s')
        if proc.returncode or proc.stdout or not marker.is_file():
            raise SystemExit(f'{name} failed: {proc.stdout!r} {proc.stderr!r}')
        print(name, flush=True)
