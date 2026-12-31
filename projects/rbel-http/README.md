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

## Dev timing

Pass `--server-timing` immediately after the port to publish wall time in
milliseconds on responses. The default is off. In Chrome DevTools open
Network, select the request and open Timing. Each metric is a separate
Server-Timing field. Only the following labels and numeric durations are
published. A client cannot turn this on with a query or request header.

| Metric | Measurement |
| --- | --- |
| queue | From enqueue of a complete request until the scheduler takes it to resume http/receive |
| decode | RBel JSON decode and request record creation |
| dispatch | Middleware, route matching, any handler and return through middleware |
| handler | Matched handler, including pack calls and response construction |
| encode | RBel serialization of the selected response to JSON |

**Handler is inside dispatch.** Do not add them together. Dispatch minus
handler approximates routing and middleware time, including probe overhead.
A short circuit or unmatched route has no handler sample. Repeated invocations
of a phase in one request accumulate. Transport failures and uncaught errors
before a response have no timing fields.

The library takes monotonic microsecond stamps using `(rbel/trace '(stamp))`
on the evaluator thread. Subtract stamps on that thread only. This operation
does not start a full function profile or disable compiled paths. The intervals
include scheduling interruptions and the cost of entering and leaving the
measured work. They exclude time between probes. Queue excludes socket reads,
host request conversion and the time from dequeue through evaluator resumption.
Rust response parsing, framing, socket writes, nginx, TLS and the network are
outside these metrics. Delivery and browser rendering finish after headers
are sent. Compare off and on using a separate end-to-end measurement.

Run `bash tests/compare.sh` before deploying on a machine with port
18763 free. It uses the same executable and Hello World documents in four
runs (off, on, on, off), discards warmups and reports curl loopback time
to first byte for 100 GETs per mode. This includes a TCP connection per
request. Repeat on the deployment machine before drawing conclusions.
