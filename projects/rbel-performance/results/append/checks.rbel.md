# Bel append conformance

The bootstrap directive runs each assertion both in the private runtime and through the public Bel evaluator.

```rbel code bootstrap
(def assert-append (ok label)
  (if ok t (err label)))
```

With no arguments, `append` returns `nil`. A single argument is returned
as is. In longer calls, empty prefixes contribute no elements and the final
argument can be a dotted tail.

```rbel code bootstrap
(assert-append (and (id (append) nil)
                    (id (append 'only) 'only)
                    (id (append nil 'tail) 'tail)
                    (= (append '(a b) 'tail) '(a b . tail))
                    (= (append nil '(a) nil '(b) 'tail) '(a b . tail)))
               'append-arity-and-tails)
```

`append` copies the pairs that form each prefix's spine. The copy keeps
the original elements and shares the final tail. Mutating a prefix pair
leaves the copied spine intact, and mutating the shared tail is visible
through the result.

```rbel code bootstrap
(let element (join 'shared nil)
  (let left (list element 'second)
    (let right (list 'last)
      (let copied (append left right)
        (assert-append
          (and (no (id copied left))
               (no (id (cdr copied) (cdr left)))
               (id (car copied) element)
               (id (cdr (cdr copied)) right)
               (id (append right) right)
               (id (append nil right) right)
               (id (append nil nil right) right)
               (let changed (xdr (cdr left) (list 'new))
                 (id (cdr (cdr copied)) right))
               (let changed (xdr right (list 'changed))
                 (= copied '((shared) second last changed))))
          'append-sharing)))))
```

`list` allocates a fresh spine from its arguments. Applying it to an
existing argument list leaves the result intact when that list is shortened.

```rbel code bootstrap
(let args (list 'a 'b)
  (let fresh (apply list args)
    (assert-append
      (and (no (id args fresh))
           (no (id (cdr args) (cdr fresh)))
           (let changed (xdr args nil)
             (= fresh '(a b))))
      'list-fresh-spine)))
```

An invalid nonfinal argument fails with the usual pair-access error.

```rbel code runtime
(assert-append (= (repl-host 'evaluate 'code '(append 'atom nil))
                  '(error "expected a pair"))
               'public-append-invalid-prefix)
(assert-append (= (repl-host 'evaluate 'code '(append '(a . broken) nil))
                  '(error "expected a pair"))
               'public-append-improper-prefix)
(assert-append (= (repl-host 'evaluate 'code '(append '(a) 'atom nil))
                  '(error "expected a pair"))
               'public-append-invalid-middle)
```


Public append observes the caller's later definition of cons. Restore it inside the same top-level form.

```rbel code
(let saved cons
  (let installed (set cons (fn args 'custom-cons))
    (let observed (append '(a) 'tail)
      (let restored (set cons saved)
        (assert-append (id observed 'custom-cons) 'public-cons-redefinition)))))
```

The private append observes replacements of cons and apply. Restore the
previous binding before any other code uses it.

```rbel code runtime
(let saved cons
  (let installed (rbel-bind 'cons (fn (first rest) 'custom-cons))
    (let observed (append '(a) 'tail)
      (let restored (rbel-bind 'cons saved)
        (assert-append (id observed 'custom-cons) 'runtime-cons-redefinition)))))

(let saved apply
  (let installed (rbel-bind 'apply (fn args 'custom-apply))
    (let observed (append '(a) 'tail)
      (let restored (rbel-bind 'apply saved)
        (assert-append (= observed '(a . custom-apply)) 'runtime-apply-redefinition)))))
```
