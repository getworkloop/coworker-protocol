# HTTP servers

Declare middleware and routes in execution order. A middleware function
takes a request and a zero-argument continuation. A route takes a request.
Both return a response. Use the method, path, query and body fields of the
request record. The query is raw text without its leading question mark.

```rbel code
(namespace http/server)
(set layers nil)

(define-function timed-handler (handler request)
  (let start (rbel/trace '(stamp))
    (let result (handler request)
      (rbel/capability "http/timing" (list 'handler start (rbel/trace '(stamp))))
      result)))

(define-function use (middleware)
  (set layers (append layers (list middleware))))
(export use)

(define-function route (method path handler)
  (use (function (request next)
         (let verb (record/get request 'method)
           (if (and (= path (record/get request 'path))
                    (or (= verb method) (and (= verb "HEAD") (= method "GET"))))
               (if timing (timed-handler handler request)
                   (handler request))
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

(define-function decode (data)
  (let (method path query body) (json/decode data)
    (record/create 'method method 'path path 'query query 'body body)))

(define-function encode (response)
  (json/encode response
    (list (json/schema/types/array) (json/schema/items (json/schema/types/string)))))

(define-function timed-response (data)
  (bel/withs (start (rbel/trace '(stamp))
              request (decode data)
              decoded (rbel/trace '(stamp))
              result (dispatch layers request)
              dispatched (rbel/trace '(stamp))
              body (encode result)
              encoded (rbel/trace '(stamp)))
    (rbel/capability "http/timing" (list 'decode start decoded))
    (rbel/capability "http/timing" (list 'dispatch decoded dispatched))
    (rbel/capability "http/timing" (list 'encode dispatched encoded))
    body))

(define-function serve-one ()
  (let data (rbel/capability "http/receive" "")
    (rbel/capability "http/respond"
      (if timing
          (timed-response data)
          (encode (dispatch layers (decode data)))))))

(define-function run ()
  (set timing (rbel/capability "http/timing" nil))
  (rbel/capability "http/listen" port-text)
  (while t (serve-one)))
(export run)

(define-function listen (port)
  (set port-text (rbel/integer/to-text port))
  (rbel/capability "schedule" "(http/server/run)"))
(export listen)
```
