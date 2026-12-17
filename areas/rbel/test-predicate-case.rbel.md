# Predicate cases

Only the first matching branch runs. An unused expression would raise an
error if evaluated. Replacing a predicate changes the next dispatch.

```rbel example=predicate-case-short-circuits-and-observes-live-predicates
(bel/pcase 'a bel/symbol 'first bel/char (bel/car 'unexpected) 'other)
=> first

(bel/pcase 'a bel/number (bel/car 'unexpected) bel/symbol 'second 'other)
=> second

(bel/pcase 'a bel/char 'wrong)
=> nil

(bel/pcase (bel/car 'unexpected) 'default)
=> default

(let saved bel/symbol
  (set bel/symbol (fn (x) (do (set pcase-observed x) nil)))
  (let result (bel/pcase 'a bel/symbol (bel/car 'unexpected) bel/char (bel/car 'unexpected) 'other)
    (set bel/symbol saved)
    (list result pcase-observed)))
=> (other a)
```
