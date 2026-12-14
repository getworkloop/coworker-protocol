# Predicate cases

Only the first matching branch runs. An unused expression would raise an
error if evaluated. Replacing a predicate changes the next dispatch.

```rbel example=predicate-case-short-circuits-and-observes-live-predicates
(pcase 'a symbol 'first char (car 'unexpected) 'other)
=> first

(pcase 'a number (car 'unexpected) symbol 'second 'other)
=> second

(pcase 'a char 'wrong)
=> nil

(pcase (car 'unexpected) 'default)
=> default

(let saved symbol
  (set symbol (fn (x) (do (set pcase-observed x) nil)))
  (let result (pcase 'a symbol (car 'unexpected) char (car 'unexpected) 'other)
    (set symbol saved)
    (list result pcase-observed)))
=> (other a)
```
