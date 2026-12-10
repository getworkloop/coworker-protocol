# Function profile check

This synthetic initialization response uses the Codex adapter's object schema
and checks its identifier and result. It does not run the Codex app server.

```rbel code
(load "../../rbel/stdlib/json/json.rbel.md")

(def trace-check/decode ()
  (let response
    (std/json/decode "{\"id\":\"initialize\",\"result\":{\"userAgent\":\"synthetic\",\"platformFamily\":\"unix\"}}"
                     (list (std/json/schema/types/object)))
    (if (or (no (= (std/field response "id") "initialize"))
            (no (std/field response "result")))
        (err 'trace-check-invalid-response))
    'trace-check-ok))

```
