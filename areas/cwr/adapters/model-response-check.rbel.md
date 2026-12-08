# Response source boundary

```rbel code=check
(load "model-response.rbel.md")
(if (no (= (cwr/history-through '(earlier source later) 'source) '(earlier source)))
    (err 'wrong-source-boundary))
(eif problem (cwr/history-through '(earlier later) 'source)
  nil
  (err 'missing-source-accepted))
(rbel/write-text "response-source-check-passed
" rbel/stdout)
```
