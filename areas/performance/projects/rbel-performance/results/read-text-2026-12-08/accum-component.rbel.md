# Isolated accumulation benchmarks

## Captured list accumulation

Build a list of eight symbols with a captured local binding. These cases keep
all mutations and location lookup inside the timed expression. The `push` case
uses the ordinary generalized-place path; the `set` control produces the same
result without `push`. Both run through the public Bel evaluator.

```rbel id=captured-list-push-8 example
(let acc nil
  (do (map (fn (x) (push x acc)) '(a b c d e f g h))
      (rev acc)))
=> (a b c d e f g h)
```

```rbel id=captured-list-set-8 example
(let acc nil
  (do (map (fn (x) (set acc (cons x acc))) '(a b c d e f g h))
      (rev acc)))
=> (a b c d e f g h)
```
