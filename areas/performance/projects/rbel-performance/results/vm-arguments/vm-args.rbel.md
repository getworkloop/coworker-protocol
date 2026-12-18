# VM positional and rest parameters

The bootstrap and public evaluator must preserve argument value identity and shadow earlier bindings with later parameters. The private VM constructs fresh cells for a host call. Public Bel apply shares the caller’s supplied list, as its evaluator specifies.

```rbel code bootstrap
(def assert-binding (value name) (if value t (err name)))
(assert-binding (id ((fn () 'empty)) 'empty) 'zero-arguments)
(assert-binding (id ((fn (x x) x) 'first 'second) 'second) 'duplicate-parameters)
(assert-binding (id ((fn (x . tail) tail) 'first) nil) 'empty-rest)
```

```rbel code runtime
(let shared (join 'same nil)
  (let args (list 'ignored shared 'last)
    (let take-rest (fn (first . rest) rest)
      (let result (apply take-rest args)
        (let again (apply take-rest args)
          (assert-binding
            (and (id (car result) shared)
                 (no (id result (cdr args)))
                 (no (id result again))
                 (no (id (cdr result) (cdr (cdr args))))
                 (let changed (xdr result nil) (= again (cdr args))))
            'rest-identity))))))
(let xs (list 'first 'last)
  (let copied (apply (fn args args) xs)
    (assert-binding (and (= copied xs) (no (id copied xs))) 'all-rest)))
```

```rbel code
(let xs (list 'head 'middle 'last)
  (let tail (apply (fn (first . rest) rest) xs)
    (assert-binding
      (and (id tail (cdr xs))
           (id (cdr tail) (cdr (cdr xs)))
           (id (apply (fn args args) xs) xs)
           (let changed (xdr tail nil) (= xs '(head middle))))
      'public-apply-shares-rest)))
```

Mutating the live parameter list changes an existing VM closure's positional and dotted bindings.

```rbel code runtime
(let parms (list 'x)
  (let installed (rbel-bind 'make-probe
                   (list 'lit 'mac (fn () (list 'rbel-closure parms 'x))))
    (let probe (make-probe)
      (let original (probe 'one)
        (let changed (xdr parms (list 'x))
          (let doubled (probe 'one 'two)
            (let changed (xdr parms 'x)
              (assert-binding (and (id original 'one) (id doubled 'two)
                                   (= (probe 'one 'two 'three) '(two three)))
                              'live-parameter-list))))))))
```
