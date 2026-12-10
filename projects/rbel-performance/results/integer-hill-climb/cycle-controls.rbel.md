# Public tail-recursion controls

All cases use the same prepared 38-character list and the public evaluator.

```rbel code
(set cycle-control-text "-18446744073709551616000000000000000000")
(def cycle-control-direct (xs)
  (if xs (cycle-control-direct (cdr xs)) t))
(def cycle-control-let (xs)
  (if xs (let next (cdr xs) (cycle-control-let next)) t))
(def cycle-control-nonrecursive (xs)
  (let next (cdr xs) (if (atom next) nil t)))
```

```rbel id=cycle-control-direct example
(cycle-control-direct cycle-control-text)
=> t
```

```rbel id=cycle-control-let example
(cycle-control-let cycle-control-text)
=> t
```

```rbel id=cycle-control-nonrecursive example
(cycle-control-nonrecursive cycle-control-text)
=> t
```

```rbel id=cycle-control-production example
(rbel/integer/finite-spine cycle-control-text cycle-control-text)
=> t
```
