# HTTP servers

Declare middleware and routes in execution order. A middleware function
takes a request and a zero-argument continuation. A route takes a request.
Both return a response. Use the method, path, query and body fields of the
request record. The query is raw text without its leading question mark.

```rbel code
(namespace http/server)
(set layers nil)

(define-function use (middleware)
  (set layers (append layers (list middleware))))
(export use)

(define-function route (method path handler)
  (use (function (request next)
         (let verb (record/get request 'method)
           (if (and (= path (record/get request 'path))
                    (or (= verb method) (and (= verb "HEAD") (= method "GET"))))
               (handler request)
               (next))))))
(export route)

(define-function get (path handler) (route "GET" path handler))
(define-function post (path handler) (route "POST" path handler))
(export get)
(export post)

(define-function response (status body . headers)
  (append (list (rbel/integer/to-text status) body) headers))
(export response)

(define-function text (body (optional status 200))
  (response status body "Content-Type" "text/plain; charset=utf-8" "Cache-Control" "no-store"))
(define-function html (body (optional status 200))
  (response status body "Content-Type" "text/html; charset=utf-8" "Cache-Control" "no-store"))
(export text)
(export html)

(define-function dispatch (remaining request)
  (if remaining
      (let layer (first remaining)
        (layer request (function () (dispatch (rest remaining) request))))
      (text "Not found" 404)))

(define-function serve-one ()
  (let (method path query body) (json/decode (rbel/capability "http/receive" ""))
    (let request (record/create 'method method 'path path 'query query 'body body)
      (rbel/capability "http/respond"
        (json/encode (dispatch layers request)
          (list (json/schema/types/array) (json/schema/items (json/schema/types/string))))))))

(define-function run ()
  (rbel/capability "http/listen" port-text)
  (while t (serve-one)))
(export run)

(define-function listen (port)
  (set port-text (rbel/integer/to-text port))
  (rbel/capability "schedule" "(http/server/run)"))
(export listen)
```
