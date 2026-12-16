# Response source boundary

```rbel code=check
(require "model-response.rbel.md")
(if (not (= (cwr/collect--history '(earlier source later) 'source) '(earlier source)))
    (err 'wrong-source-boundary))
(eif problem (cwr/collect--history '(earlier later) 'source)
  nil
  (err 'missing-source-accepted))
(rbel/write-text "response-source-check-passed
" rbel/stdout)
```
