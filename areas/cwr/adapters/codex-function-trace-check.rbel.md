# Function profile check

This synthetic initialization response uses the Codex adapter's object schema
and checks its identifier and result. Pass `slow-json/decode` to profile the RBel reader.
The default uses the host. Neither starts the Codex app server.

```rbel code
(namespace nil)

(define-function trace-check/decode ((o decode json/decode))
  (let response
    (decode "{\"id\":\"initialize\",\"result\":{\"userAgent\":\"synthetic\",\"platformFamily\":\"unix\"}}"
            (list (json/schema/types/object)))
    (if (or (not (= (record/get response "id") "initialize"))
            (not (record/get response "result")))
        (error 'trace-check-invalid-response))
    'trace-check-ok))

```
