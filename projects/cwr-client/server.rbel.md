```rbel code
(namespace demo)
(require "hello/pack.rbel.md")
(require "prototype/pack.rbel.md")
(define-function home (request) (http/server/text (application/home)))
(set lambda function)
(define-function proto (request)
  (http/server/html (http/server/measure "prototype" (lambda () (prototype/page)))))
(http/server/use http/server/timing)
(http/server/get "/" home)
(http/server/get "/proto" proto)
(http/server/listen 18765)
```
