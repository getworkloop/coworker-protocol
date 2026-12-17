# OpenRouter Decisions adapter

The Coworker Runtime ([[CWR]]) sends a Decisions request through host-provided
HTTP. The caller selects the endpoint and provides the request object; the
host supplies authorization and returns the complete response.

```rbel code=openrouter-decisions
(namespace cwr)
(define-function adapters/openrouter/request--decisions (endpoint request)
  (rbel/capability "http"
    (list 'object
      (list "endpoint" endpoint)
      (list "body" request))))
(export adapters/openrouter/request--decisions)
```

For example, a caller can select a test endpoint and provide the model's
request:

```text
(cwr/adapters/openrouter/request--decisions
  "https://example.test/decisions"
  (list 'object (list "model" "example-model")))
```

The HTTP host receives that endpoint and request body, so tests and
applications can choose their own connection.
