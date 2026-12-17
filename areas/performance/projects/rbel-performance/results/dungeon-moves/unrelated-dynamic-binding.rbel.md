# Numeric comparison under an unrelated dynamic binding

The prepared value is the Bel number two. Both examples check the same
successful comparison. Each sample times one evaluation after checking
the expectation.

```rbel code
(set bench/dynamic-two 2)
(def bench/dynamic-compare (row n)
  (and (id (car row) 'yes) (<= n 3)))
```

```rbel id=lexical-binding example
(let throw 'unused (bench/dynamic-compare '(yes) bench/dynamic-two))
=> t
```

```rbel id=dynamic-binding example
(dyn throw 'unused (bench/dynamic-compare '(yes) bench/dynamic-two))
=> t
```
