# Identity search through session-like bindings

Three distinct but structurally equal objects identify rows. The repeated
key must select its first row, with matching identity rather than a copy.

```rbel code
(namespace nil)
(set bench/key (list 'token)
     bench/other (list 'token)
     bench/absent (list 'token))
(set bench/row (list bench/key 'first))
(set bench/rows (list (list bench/other 'other) bench/row (list bench/key 'duplicate)))
(def bench/by-id (key rows)
  (bel/find (fn (entry) (id key (car entry))) rows))
(def bench/id-tail (key rows)
  (some (fn (entry) (id (car entry) key)) rows))
```

```rbel id=echo-identity-hit example calls=40
(id (bench/by-id bench/key bench/rows) bench/row)
=> t
```

```rbel id=echo-identity-miss example calls=40
(bench/by-id bench/absent bench/rows)
=> nil
```

```rbel id=echo-identity-tail example calls=40
(id (bench/id-tail bench/key bench/rows) (cdr bench/rows))
=> t
```
