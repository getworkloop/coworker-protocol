# Function profile check

This synthetic initialization response uses the Codex adapter's object schema
and checks its identifier and result. It does not run the Codex app server.

```rbel code
(namespace nil)
(require "~@/areas/rbel/stdlib/json/json.rbel.md")

(define-function trace-check/decode ()
  (let response
    (std/json/decode "{\"id\":\"initialize\",\"result\":{\"userAgent\":\"synthetic\",\"platformFamily\":\"unix\"}}"
                     (list (std/json/schema/types/object)))
    (if (or (not (= (record/get response "id") "initialize"))
            (not (record/get response "result")))
        (error 'trace-check-invalid-response))
    'trace-check-ok))

```
