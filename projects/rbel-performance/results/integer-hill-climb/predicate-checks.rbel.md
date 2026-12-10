# Number predicate checks

These cases exercise the guarded fast path and its public fallback.

```rbel code
(set predicate-natural (read '("42"))
     predicate-negative (read '("-7"))
     predicate-ratio (read '("3/2")))
```

```rbel id=natural example
(list (number predicate-natural) (real predicate-natural) (int predicate-natural) (whole predicate-natural) (pint predicate-natural))
=> (t t t t t)
```

```rbel id=negative example
(list (number predicate-negative) (real predicate-negative) (int predicate-negative) (whole predicate-negative) (pint predicate-negative))
=> (t t t nil nil)
```

```rbel id=ratio example
(list (number predicate-ratio) (real predicate-ratio) (int predicate-ratio))
=> (t t nil)
```

```rbel id=non-unary example
(number '(lit num (+ (x) (t)) (+ nil (t))))
=> t
```

```rbel id=not-number example
(list (number '(lit num (+ (t) (t)))) (number 'anything))
=> (nil nil)
```

```rbel id=compact example
(list (number (rbel/integer/from-text "1000"))
      (onerr 'unsupported (int (rbel/integer/from-text "1000"))))
=> (t unsupported)
```
