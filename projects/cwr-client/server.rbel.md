```rbel code
(require "hello/pack.rbel.md")
(define-function home (request) (http/server/text (application/home)))
(http/server/get "/" home)
(http/server/listen 18763)
```
