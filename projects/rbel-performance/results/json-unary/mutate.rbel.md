# In-place edit of the public addition function

Prepare one before the check since benchmark expressions read numbers
differently from the CLI. Replace the body of the public closure, call
it and restore its original body. Check the returned value before the
runner repeats the expression. Run this document on its own.

```rbel code
(set probe/one 1)
```

```rbel example id=mutate-plus
(let slot (cddr (cddr +)) (let saved (car slot) (xar slot '(quote replaced)) (let answer (+ probe/one) (xar slot saved) answer)))
=> replaced
```
