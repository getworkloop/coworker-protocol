# Native RBel HTTP

Build with `cargo build --release --locked` here. Run a trusted program with
`target/release/rbel-http 8080 http-server.rbel.md example.rbel.md`.
The first argument grants a loopback port. The remaining arguments load
RBel documents in order. Port zero grants an ephemeral port for tests.
Supply native resource flags after the port and before the documents.
For example, `target/release/rbel-http 0 --resource test-page page.html http-server.rbel.md tests/count.rbel.md`
serves a local UTF-8 file at /page. The fixture declares
`(bind-resources '((~page test-page)))` and calls
`(http/server/html (std/io/read-text "~page"))` on each GET.

## Example program

Save this as example.rbel.md. The server library uses the http/server
namespace so an outbound client can keep its existing http/get binding.

```rbel code
(define-function log-request (request next)
  (bel/pr (record/get request 'path))
  (next))
(define-function home (request) (http/server/html "<p>Welcome</p>"))
(define-function send-message (request)
  (http/server/text (record/get request 'body) 201))

(http/server/use log-request)
(http/server/get "/" home)
(http/server/post "/messages" send-message)
(http/server/listen 8080)
```

[The library](http-server.rbel.md) runs middleware and routes in declaration
order. Return a response to stop or call `(next)` to continue. Paths match
exactly without the query. GET also handles HEAD. Register any verb with
`(http/server/route "PATCH" "/messages" handler)`. A miss returns 404.
Text and HTML take a body and optional status, default to 200 and set
no-store. For other policies pass status, body and alternating header
names and values to `http/server/response`.

## Execution and limits

During startup the library registers one trusted expression with
`schedule`. The Rust host closes registration before scheduling it.
RBel calls http/listen and loops over http/receive and http/respond.
The scheduler parks the evaluator until Hyper supplies a complete request.
The receive reply is a JSON array of method, path, raw query and UTF-8
body. The response array carries decimal status, UTF-8 body and header
pairs. Hyper handles framing and HEAD body suppression. Network data is
never evaluated. The host grants no outbound HTTP access.

One evaluator runs handlers serially. There are 32 concurrent HTTP/1
connections, one request per connection, a 16 KiB read buffer limit,
a 16 KiB body limit and a five-second connection deadline. A full
16-call queue returns 503. A disconnected client loses its reply and
cannot undo effects. A handler error returns 500 and reloads the program,
losing in-memory state. The connection deadline cannot preempt application
code. Use short, terminating handlers.

Run `bash tests/http.sh` after building. The independent fixture exercises
state across GET and HEAD, partial requests, disconnect, error recovery,
middleware, response policy, dispatch and the listener grant. See the
[plain text demo](../cwr-client/README.md) for deployment and TLS checks.
