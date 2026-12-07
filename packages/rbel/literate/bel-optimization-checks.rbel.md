# Published Bel operations with mutable bindings

These examples use PG’s library to check pair identity and changes to the
functions used by equality, table lookup, and unary arithmetic.

```rbel code
(import "bel.rbel.md")
```

```rbel example=search-returns-the-live-tail
(let rows '((a . first) (b . second) (b . third))
  (id (some [= (car _) 'b] rows) (cdr rows)))
=>
t
```

```rbel example=character-decoding-returns-the-live-entry
(let rows (list '(a . (x)) '(b . (y z)))
  (id (gets '(y z) rows) (cadr rows)))
=>
t
```

```rbel example=custom-table-predicate
(let calls (join)
  (let entry (get 'missing '((first . x) (second . y))
                  (fn (key ignored) (do (xar calls key) (id key 'second))))
    (list entry (car calls))))
=>
((second . y) second)
```

```rbel example=empty-search-leaves-its-predicate-untouched
(some '(lit clo malformed (_) (f (car _) k)) nil)
=>
nil
```

```rbel example=dynamic-equality-helper
(dyn all (fn args 'dynamic-answer) (= 'a 'b))
=>
dynamic-answer
```

```rbel example=mutation-of-an-equality-helper
(let cell (car (where all))
  (let previous (cdr cell)
    (after (do (= 'a 'a)
               (xdr cell (fn args 'new-answer))
               (= 'a 'b))
           (xdr cell previous))))
=>
new-answer
```

```rbel example=append-copies-prefix-and-shares-final-tail
(let xs (list 'a 'b)
  (let tail (list 'c 'd)
    (let result (append xs tail)
      (list (id result xs) (id (cdr result) (cdr xs)) (id (cddr result) tail)))))
=>
(nil nil t)
```

```rbel example=udrop-returns-the-original-dotted-tail
(let tail (join 'end 'dotted)
  (id (udrop '(u u) (join 'a (join 'b tail))) tail))
=>
t
```

```rbel example=unary-division-preserves-remainder-and-quotient-sharing
(let xs '(u u u u u)
  (let q (list 'prefix)
    (let result (i/ xs '(u u) q)
      (list (id (cadr result) (cddr (cddr xs))) (id (lastcdr (car result)) i1)
            (id (car result) q) (car result)))))
=>
(t t nil (prefix t t))
```

```rbel example=zero-quotient-preserves-the-initial-accumulator
(let xs '(a)
  (let q (list 'original)
    (let result (i/ xs '(b c) q)
      (list (id (car result) q) (id (cadr result) xs)))))
=>
(t t)
```

```rbel example=division-through-an-alias-observes-dynamic-helper
(let divide i/
  (dyn i+ (fn args 'dynamic) (divide '(a) '(b))))
=>
(dynamic nil)
```

```rbel example=division-observes-a-mutated-helper-cell
(let cell (car (where i+))
  (let previous (cdr cell)
    (after (do (i/ '(a b) '(b))
               (xdr cell (fn args 'replacement))
               (i/ '(a b) '(b)))
           (xdr cell previous))))
=>
(replacement nil)
```

```rbel example=unary-product-shares-its-last-repeated-list
(let x (list 'a 'b)
  (let product (i* x '(u u u))
    (list product (id product x) (id (cddr (cddr product)) x))))
=>
((a b a b a b) nil t)
```

```rbel example=factor-retains-an-explicit-divisor
(let d (list 'u 'u)
  (let factors (factor '(a b c d e f) d)
    (list factors (id (car factors) d) (id (lastcdr (cadr factors)) i1))))
=>
(((u u) (u u t)) t t)
```

```rbel example=fn-expansion-resolves-list-in-the-caller
(let list (fn args 'local-list)
  (fn (x) x))
=>
local-list
```

```rbel example=fn-expansion-preserves-the-parameter-object
(let params '(x)
  (let closure ((macro () (list 'fn params 'x)))
    (id (car (cdr (cdr (cdr closure)))) params)))
=>
t
```

```rbel example=returning-handler-preserves-table-identity-and-inner-catch
(dyn err (fn (_) 'fixed)
  (let row (cons 'k 'v)
    (list (id row (get 'k (list row)))
          (car 'bad)
          (try (car 'bad) (catch problem problem)))))
=>
(t fixed type-error)
```

```rbel example=onerr-can-exit-a-pending-operation
(list (onerr 'failed (= '(a b) '(a b)))
      (onerr 'caught (udrop '(t t) (car 'bad))))
=>
(t caught)
```

```rbel example=fresh-argument-spine
(let original (list (join 'a 'b) 'c)
  (let duplicate (apply list original)
    (list (id original duplicate) (id (cdr original) (cdr duplicate))
          (id (car original) (car duplicate)))))
=>
(nil nil t)
```

```rbel example=own-global-helpers
(list (dyn id (fn args 'from-id) (no 'a))
      (dyn append (fn args 'from-append) (list 'a)))
=>
(from-id from-append)
```

```rbel example=dynamic-x-affects-library-predicates-and-do
(list (dyn x 'a (no nil))
      (dyn x nil (do 'first 'second)))
=>
(nil first)
```

```rbel example=bad-arity-still-calls-handler
(dyn err (fn (problem) 'replacement)
  (list (no 'one 'too-many) (no nil)))
=>
(replacement t)
```

```rbel example=identity-table-predicates
(let key (list 'x)
  (let rows (list (join (list 'x) 'first) (join key 'second))
    (list (cdr (get key rows)) (cdr (get key rows id))
          (id (get key rows id) (cadr rows))
          (get (list 'x) rows id))))
=>
(first second t nil)
```

```rbel example=identity-table-values
(let value (list 'x)
  (let rows (list (join 'first (list 'x)) (join 'second value))
    (list (car (gets value rows)) (car (gets value rows id))
          (let id (fn args t) (car (gets 'missing rows id))))))
=>
(first second first)
```

```rbel example=case-expands-with-a-fresh-variable-and-the-original-operand
(let expand (fn (form)
              (let let (macro args (list 'quote args))
                ((macro () form))))
  (let operand (list 'quote 'tag)
    (let call (list 'case operand 'tag 'yes 'no)
      (let a (expand call)
        (let b (expand call)
          (list (id (car a) (car b)) (id (car (car a)) vmark)
                (id (cadr a) operand) (id (car a) (cadr (cadr (caddr a))))))))))
=>
(nil t t t)
```

```rbel example=with-observes-a-mutated-hug-and-case-observes-a-dynamic-selector
(let cell (car (where hug))
  (let old (cdr cell)
    (after
      (list (with (x 'first) x)
            (do (xdr cell (fn args '((x 'second)))) (with (x 'first) x))
            (dyn cadr (fn (_) ''dynamic) (case 'x x 'first)))
      (xdr cell old))))
=>
(first second dynamic)
```

```rbel example=case-default-with-a-cyclic-template-table
(let ctx (car (cddr (cddr (ccc (fn (k) k)))))
  (let metadata (cadr (cddr ctx))
    (let original (car metadata)
      (let one (list (get case original id))
        (do (xdr one one)
            (after (do (xar metadata one) (case ignored 'ok))
                   (xar metadata original)))))))
=>
ok
```

```rbel example=evaluator-binding-preserves-first-cell-and-checks-the-whole-stack
(let key (list 'key)
  (let first (join key 'first)
    (let second (join key 'second)
      (let frame (list (list smark 'bind first) nil)
        (let stack (list frame (list (list smark 'bind second) nil))
          (list (id (binding key stack) first) (binding (list 'key) stack)
                (dyn caddr (fn (_) second) (id (binding key stack) second))
                (try (binding key (list frame 'bad)) (catch problem problem))))))))
=>
(t nil t type-error)
```

```rbel example=pg-interprets-an-early-macro
(bel '(dyn outside 'yes (let local outside local)))
=>
yes
```

```rbel example=pg-calls-its-live-backquote-expander
(bel '(dyn bqex (lit clo nil args (quote ((quote replacement) t)))
        (bquote (x (comma unbound)))))
=>
replacement
```

```rbel example=literal-returns-fresh-list-tails-and-observes-helper-changes
(let a (literal t)
  (let b (literal t)
    (do (xar a 'changed)
        (list a b (literal nil) (literal \x) (variable (uvar))
              (dyn caris (fn args 'replacement) (literal '(something)))))))
=>
((changed nil o apply) (t nil o apply) (nil o apply) (char stream) t replacement)
```

```rbel example=literal-and-variable-only-inspect-the-required-cyclic-data
(let loop (list 'lit)
  (do (xdr loop loop) (list (literal loop) (variable loop))))
=>
(t nil)
```

```rbel example=logic-macros-preserve-values-and-let-uses-the-callers-fn
(let value (list 'chosen)
  (let touched (join)
    (let replace (fn (x) (list 'local x))
      (list (id (or nil value (xar touched 'evaluated)) value)
            (id (and t value) value) (car touched)
            (let fn (macro args (list 'quote replace)) (let x 'input x))))))
=>
(t t nil (local input))
```

```rbel example=number-recognizes-live-values
(let real (list '+ (list t) (list t))
  (let value (list 'lit 'num real '(+ nil (t)))
    (list (number value)
          (do (xar real 'bad-sign) (number value))
          (number -2/3) (number 2+3i)
          (number '(lit num (+ (other) (t)) (+ nil (t)))))))
=>
(t nil t t t)
```

```rbel example=number-observes-dynamic-and-mutated-match
(let recognize number
  (let cell (car (where match))
    (let saved (cdr cell)
      (after
        (list (recognize 1)
              (dyn match (fn args 'dynamic) (recognize 1))
              (do (xdr cell (fn args 'replacement)) (recognize 1)))
        (xdr cell saved)))))
=>
(t dynamic replacement)
```

```rbel example=number-observes-a-changed-backquote-helper
(let cell (car (where bqex))
  (let saved (cdr cell)
    (after (do (number 1)
               (xdr cell (fn args (err 'changed-backquote)))
               (try (number 1) (catch problem problem)))
           (xdr cell saved))))
=>
changed-backquote
```

```rbel example=ordered-chains-compare-adjacent-values
(list (apply < 0 1 '(2 3)) (>= 3 3 1 0)
      (< 0 2 2 3) (> 3 2 1 1)
      (apply <= (nof 32 1)) (apply <= (nof 33 1)))
=>
(t t nil nil t t)
```

```rbel example=ordered-chains-evaluate-all-operands-in-order
(let seen nil
  (list (< (do (push 'a seen) 2)
           (do (push 'b seen) 1)
           (do (push 'c seen) 3))
        seen))
=>
(nil (c b a))
```

```rbel example=ordered-chains-preserve-mixed-type-short-circuiting
(list (< 2 1 'a)
      (try (< 1 2 'a) (catch problem problem))
      (<= 1/2 1 3/2) (< 'a 'b 'c) (< 0 128 129))
=>
(nil incomparable t t t)
```

```rbel example=ordered-chains-use-the-current-comparator
(let cell (car (where bin<))
  (let saved (cdr cell)
    (after
      (list (dyn bin< (fn args nil) (< 1 2 3))
            (< 1 2 (do (xdr cell (fn args nil)) 3)))
      (xdr cell saved))))
=>
(nil nil)
```
