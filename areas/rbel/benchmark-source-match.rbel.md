# Ordered source matching

Locate a clause in prepared text. Both sources contain 1,006 characters.
The first match starts at zero and the second starts after 1,000 characters.
The benchmark checks the exact offsets and times the search in a warm evaluator.

```rbel code
(require "benchmark-fixtures/source-match.rbel.md")
```

```rbel id=source-match-early-1006 example
(bench/find-clause "target" bench/source-match-early bench/source-match-zero)
=> (lit num (+ nil (t)) (+ nil (t)))
```

```rbel id=source-match-late-1006 example
(bench/find-clause "target" bench/source-match-late bench/source-match-zero)
=> (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```
