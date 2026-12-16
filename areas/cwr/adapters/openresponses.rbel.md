# OpenResponses adapter

The Coworker Runtime uses this thin wrapper to send a non-streaming
OpenResponses request through host-provided HTTP. The caller supplies the
endpoint, model, and input; the host supplies authorization. The wrapper
returns the complete response without interpreting it. It can grow to support
more of the OpenResponses specification, including streaming and tool calls.

```rbel code=openresponses
(namespace cwr)
(define-function adapters/openresponses/create (endpoint model input)
  (rbel/capability "http"
    (list 'object
      (list "endpoint" endpoint)
      (list "body" (list 'object
        (list "model" model)
        (list "input" input))))))
(export adapters/openresponses/create)
```

A host that binds `http` can use the wrapper like this:

```text
(cwr/adapters/openresponses/create "https://example.test/responses"
                                  "example-model"
                                  "Hello")
```

The host receives the supplied endpoint and a body containing the model and
input. The wrapper returns the host's response.
