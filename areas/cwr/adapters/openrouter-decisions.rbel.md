# OpenRouter Decisions

Send the questions and their criteria together. The caller knows which
question names it generated and supplies their request schema. A Python
caller can also pass an already encoded request body. The host controls
the endpoint and credentials.

```rbel code=openrouter-decisions
(namespace cwr)
(define-function adapters/openrouter/request--decisions (endpoint request (optional request-schema))
  (let reply (if request-schema
                 (http/post endpoint request (list 'request-schema request-schema))
                 (http/post endpoint request))
    (record/get reply 'body)))
(export adapters/openrouter/request--decisions)
```
