# OpenResponses

Send a text prompt to a model. The host chooses which endpoints to allow
and supplies credentials. A caller that needs fields from the reply passes
a response schema. Otherwise the complete response stays as
JSON text for the caller outside RBel.

```rbel code=openresponses
(namespace cwr)
(define-function adapters/openresponses/create (endpoint model input (optional response-schema))
  (with (body (record/create "model" model "input" input)
         request (list 'request-schema
                   '(("type" "object")
                     ("properties" (("model" (("type" "string")))
                                    ("input" (("type" "string")))))))
         reply (if response-schema
                   (http/post endpoint body request (list 'response-schema response-schema))
                   (http/post endpoint body request)))
    (record/get reply 'body)))
(export adapters/openresponses/create)
```

Structured inputs can include images and other parts with different
fields. Python encodes the complete request before handing it to RBel.

```rbel code=structured-input
(define-function adapters/openresponses/post (endpoint payload)
  (record/get (http/post endpoint payload) 'body))
(export adapters/openresponses/post)
```
