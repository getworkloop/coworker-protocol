# OpenResponses adapter

The host supplies HTTP, endpoint configuration and authorization. This initial
operation constructs a non-streaming Responses request and returns the complete
response. Streaming and tool-loop handling are future work.

```rbel code=openresponses
(def cwr/adapters/openresponses/create (endpoint model input)
  (rbel/capability "http"
    (list 'object
      (list "endpoint" endpoint)
      (list "body" (list 'object
        (list "model" model)
        (list "input" input))))))
```
