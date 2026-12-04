# Prepared ordinary `or` and `and` transformers

Resolve the live descriptor's transformer and read each syntax operand before
timing. Each timed call builds a fresh expansion when there are multiple operands.

```rbel id=private-and-transformer-two example timing=closure calls=10000
((car (cdr (cdr and))) 'first 'second)
=> (if first (and second))
```

```rbel id=private-and-transformer-three example timing=closure calls=10000
((car (cdr (cdr and))) '(quote first) 'second 'third)
=> (if (quote first) (and second third))
```

```rbel id=private-and-transformer-one example timing=closure calls=10000
((car (cdr (cdr and))) '(quote first))
=> (quote first)
```

```rbel id=private-or-transformer-two example timing=closure calls=10000
((car (cdr (cdr or))) 'first 'second)
=> ((fn (value next) (if value value (next))) first (fn nil (or second)))
```

```rbel id=private-or-transformer-three example timing=closure calls=10000
((car (cdr (cdr or))) '(quote first) 'second 'third)
=> ((fn (value next) (if value value (next))) (quote first) (fn nil (or second third)))
```

```rbel id=private-or-transformer-zero example timing=closure calls=10000
((car (cdr (cdr or))))
=> nil
```

```rbel id=private-or-transformer-one example timing=closure calls=10000
((car (cdr (cdr or))) '(quote first))
=> (quote first)
```

```rbel id=private-or-builder-control example timing=closure calls=10000
(bootstrap-or-form 'first '(or second))
=> ((fn (value next) (if value value (next))) first (fn nil (or second)))
```
