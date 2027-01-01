```rbel code
(namespace training)
(define-function ping (request) (http/server/text "ready"))
(define-function echo (request) (http/server/text (record/get request 'body)))
(define-function index (request) (http/server/html "<p>Inventory</p>"))
(define-function pass (request next) (next))
(http/server/use http/server/timing)
(http/server/get "/ping" ping)
(http/server/use pass)
(http/server/post "/echo" echo)
(http/server/get "/inventory" index)
(http/server/listen 0)
```
