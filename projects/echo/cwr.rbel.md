# Run Echo and Mirror

Load each worker and bind its handler through a function call so changes at
the prompt take effect on the next request. Echo alone may ask another
worker to respond. For a message beginning with `?`, Mirror reverses the
whole message and Echo uppercases the result.

```rbel code=project
(namespace nil)
(require "cwp.rbel.md")
(require "echo.rbel.md")
(require "mirror.rbel.md")
(define-function project/open ((optional role nil))
  (runner/open project/pack (runner/setup 'echo-graph project/names '(echo)) "echo-v2"
    (record/create 'echo (function (text)
                     (if (identical? (first text) \?)
                         (list 'delegate 'mirror echo-transform)
                         (echo-transform text)))
                   'mirror (function (text) (mirror-transform text))) role))
```
