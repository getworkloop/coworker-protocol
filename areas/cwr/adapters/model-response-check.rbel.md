# Response source boundary

```rbel code=check
(require "model-response.rbel.md")
(if (not (= (cwr/collect--history '(earlier source later) 'source) '(earlier source)))
    (error 'wrong-source-boundary))
(try problem (cwr/collect--history '(earlier later) 'source)
  nil
  (error 'missing-source-accepted))
(rbel/write-text "response-source-check-passed
" rbel/stdout)
```
