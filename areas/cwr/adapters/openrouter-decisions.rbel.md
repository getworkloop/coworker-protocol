# OpenRouter Decisions adapter

The Coworker Runtime ([[CWR]]) constructs the request; the host supplies HTTP and authorization.

```rbel code=openrouter-decisions
(def cwr/adapters/openrouter/decisions (request)
  (rbel/capability "http"
    (list 'object
      (list "endpoint" "https://openrouter.ai/api/alpha/decisions")
      (list "body" request))))
```
