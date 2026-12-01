# Quasiquote and control macro conformance

Each run of the same quasiquote allocates its own list spine and evaluates
unquote expressions in lexical scope in left-to-right order.

```rbel code runtime
(let cell (join 'effects nil)
  (let build (fn (x)
               `(,(xdr cell (join x (cdr cell))) ,(cdr cell) . tail))
    (let first (build 'one)
      (let second (build 'two)
        (if (and (= first '((one) (one) . tail))
                 (= second '((two one) (two one) . tail))
                 (no (id first second)))
            t (err 'template-evaluation))))))
```

Mutating the input form between evaluations changes the next expansion.

```rbel code runtime
(let template (list 'left)
  (let form (list 'quasiquote template)
    (let before (bel form)
      (let changed (xdr template (list 'right))
        (if (and (= before '(left)) (= (bel form) '(left right)))
            t (err 'template-mutation))))))
```

The control macros return fresh nested syntax. A mutation in a prior expansion
cannot change a later expansion.

```rbel code runtime
(let expand-or (car (cdr (cdr or)))
  (let old (expand-or 'first 'second)
    (let changed (xdr (car old) nil)
      (if (= (car (expand-or 'first 'second))
             '(fn (value next) (if value value (next))))
          t (err 'shared-or-expansion)))))
```

The regular private quasiquote observes a redefined recursive transformer,
including effects on each expansion at the same call site. Restore it before
evaluating ordinary tooling in this document.

```rbel code runtime
(let hits (join 'count nil)
  (let saved bootstrap-expand-quasiquote
    (let install
      (rbel-bind 'bootstrap-expand-quasiquote
        (fn (template) (let record (xdr hits (join 'hit (cdr hits))) '(quote changed))))
      (let expand (fn () `(test))
        (let first (expand)
          (let second (expand)
            (let restored (rbel-bind 'bootstrap-expand-quasiquote saved)
              (if (and (= first '(changed . changed)) (= second first)
                       (= (cdr hits) '(hit hit hit hit)))
                  t (err 'private-transformer-effects)))))))))
```

Control forms preserve lexical shadowing and laziness.

```rbel code runtime
(let value 'outer
  (if (and (id (or nil value (err 'or-eager)) 'outer)
           (id (case 'pick miss (err 'case-eager) pick value (err 'case-eager)) 'outer))
      t (err 'control-templates)))
```

Direct application preserves evaluation order, dotted results, and captured
caller variables. Public quasiquote and user macros continue to execute anew.

```rbel code
(mac template-probe (arg) `(join ,arg (quote tail)))
```

```rbel example=apply-and-template
(let join 'outside (apply (fn args args) join '(last)))
=> (outside last)

(template-probe 'a)
=> (a . tail)

(template-probe 'b)
=> (b . tail)
```

Replacing public quasiquote immediately changes the result of evaluating the
same program form. Restore the original binding before further examples.

```rbel code runtime
(let cell (bootstrap-global-cell 'quasiquote globe)
  (let saved (cdr cell)
    (let form (list 'quasiquote (list 'before))
      (let before (bel form)
        (let installed (bel '(mac quasiquote (x) '(quote replaced)))
          (let after (bel form)
            (let restored (xdr cell saved)
              (if (and (= before '(before)) (id after 'replaced)
                       (= (bel form) '(before)))
                  t (err 'public-macro-redefinition)))))))))
```
