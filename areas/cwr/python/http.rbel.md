# JSON POSTs from the Python host

The Python transport accepts an endpoint and a JSON body. It returns the
complete reply or raises an error. Only decode a reply that RBel will read.
The host codecs use the same schemas as the [native HTTP host](../../../coworkers/rbel-host/http.rbel.md).

```rbel code=python-post
(namespace http)
(define-function post (endpoint body . options)
  (with (request-schema (record/get options 'request-schema)
         response-schema (record/get options 'response-schema)
         payload (if request-schema (json/encode body request-schema) body)
         text (rbel/capability "http" (list endpoint payload)))
    (record/create 'body (if response-schema (json/decode text response-schema) text))))
(export post)
```
