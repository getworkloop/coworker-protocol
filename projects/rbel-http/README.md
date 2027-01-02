# Native RBel HTTP

Build the native release with `./build.sh` in this directory. It uses
[profile-guided optimization](#release-builds) by default. To skip training,
run `./build.sh --no-pgo`. Both commands publish `target/bin/rbel-http`.

Run a trusted program with
`target/bin/rbel-http 8080 http-server.rbel.md example.rbel.md`.
The first argument grants a loopback port. The remaining arguments load
RBel documents in order. Port zero grants an ephemeral port for tests.
Supply native resource flags after the port and before the documents.
For example, `target/bin/rbel-http 0 --resource test-page page.html http-server.rbel.md tests/count.rbel.md`
serves a local UTF-8 file at /page. The fixture declares
`(bind-resources '((~page test-page)))` and calls
`(http/server/html (std/io/read-text "~page"))` on each GET.

## Release builds

On a native Unix host, use a clean checkout and a stock Cargo environment.
The default build needs Python 3.9+, a C compiler with pthreads and the
active Rust toolchain's matching `llvm-profdata`. With rustup, install it
using `rustup component add llvm-tools-preview`. Keep the toolchain and
sources unchanged during the build. With dependencies already cached,
you can set `CARGO_NET_OFFLINE=true`.

```sh
./build.sh && bash tests/http.sh
```

Use `./build.sh --no-pgo && bash tests/http.sh` for a single release compile
without the Python trainer or LLVM tools. To switch back, rerun the default
command. `--pgo` explicitly selects the default. Both modes replace the
same executable only after a successful build. A failed build leaves any
previous release in place. Stop on failure to avoid staging a stale binary.
Deploy the tested executable with its matching `http-server.rbel.md`.
The running server needs no profile or training program.

For development, `cargo build --release --locked` still writes an ordinary
binary to `target/release/rbel-http`. To test that binary directly, use
`RBEL_HTTP_BIN=target/release/rbel-http bash tests/http.sh`. Run
`python3 -B -I -m unittest discover -s pgo` to check the build scripts
without compiling the server.

### How training works

[The builder](pgo/build.py) uses a fresh temporary Cargo directory and
locked release dependencies. Both passes explicitly target the Rust host
triple. Omitting the target during profile use can change crate identities
and prevent the compiler from matching counts. Only the instrumented
server links [a shutdown helper](pgo/finish.c) to flush counters after
two loopback clients verify 600 synthetic responses, including a POST
echo and a 404. Each build merges just that run's counts and discards the
training files. Scheduling can vary, so expect different profile and
executable hashes across runs.

Budget for two release compiles plus training. The guided binary can be
larger. [Why train the HTTP release?](../../memos/posts/2027-01-01-building-rbel-http.md)
explains the measured tradeoff. For comparisons, record the revision,
`rustc -vV`, `cargo -V`, build time and binary sizes. Measure complete
responses on traffic representative of your deployment.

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
The receive operation waits
for a new request, completion or cancellation. Its reply contains a
continuation or nil followed by the outcome or the request list of method,
path, raw query and UTF-8 body. The response list carries decimal status, UTF-8 body and header
pairs. These lists stay on the evaluator thread. The transport receives owned
UTF-8 data before the evaluator resumes. Deploy the binary together with
its matching http-server.rbel.md. Hyper handles framing and HEAD body suppression. Network data is
never evaluated. The host grants no outbound HTTP access.

The server admits a
second request on demand. Both handlers share a single evaluator. The
RBel library registers a scheduler callback every four native turns of
2,048 dispatches when there is work. It runs at the next eligible Bel
boundary outside a dynamic lock. This is a work budget with no guaranteed
wall-clock bound. At most two request handlers are runnable. An explicit
`http/server/await` parks the caller and starts a Bel thread to receive
more work. Waiting under lock signals an error.
Only the test gate implements this asynchronous protocol. Ordinary
builds reject unregistered waits. Synchronous native calls can still
block all requests. The server owns the request threads and their
continuations. Handlers should use ordinary returns and avoid spawning
threads that outlive their request. Up to 16 handlers
can park. There are 32 concurrent HTTP/1
connections, one request per connection, a 16 KiB read buffer limit,
a 16 KiB body limit and a five-second input deadline. Queued calls
get up to 25 additional seconds to complete. A full
16-call queue returns 503. A disconnected client loses its reply and
cannot undo effects. A caught handler error returns 500 and preserves
in-memory state, including partial mutations. The connection deadline cannot preempt application
code. Use short, terminating handlers.

[What survives a failed request?](../../memos/posts/2026-12-31-what-survives-a-failed-request.md)
follows two overlapping requests and shows what to check before retrying a write.

Run `bash tests/http.sh` after building. The independent fixture exercises
state across GET and HEAD, partial requests, disconnect, error recovery,
middleware, response policy, dispatch and the listener grant. See the
[plain text demo](../cwr-client/README.md) for deployment and TLS checks.

Run `bash tests/concurrency.sh` to build a separate test binary with
the `test-gate` feature. The tests hold one request at a controlled
wait or signal from inside a computation, then start a second request.
They check response and timing isolation, atomic sections, cleanup,
capacity and delayed completions after disconnect. The file-based test
provider runs only in a temporary directory.

## Dev timing

Register timing before the routes to inspect. Remove the registration
to turn it off. There is no command line switch. In Chrome DevTools open
Network, select the request and open Timing. Each field reports milliseconds.

```lisp
(http/server/use http/server/timing)
(http/server/measure "lookup" (function () (lookup-item)))
```

Call measure inside a handler or middleware. It calls the zero-argument
function once and returns its value, with or without instrumentation.
Use constant public labels, never user data or private identifiers. Start
with an ASCII letter, followed by letters, digits, underscores or hyphens,
up to 32 characters total. Invalid names and the five reserved names below
are ignored. The host retains the last 32 completed samples per request.
Repeated names produce separate samples. Each nested span is included in
its parent. An uncaught error discards the samples for that request.

Registration prepares the early measurements. Publication requires that
dispatch reaches the middleware. An earlier short circuit emits nothing.
A later short circuit still measures dispatch but skips the handler.

| Metric | Measurement |
| --- | --- |
| queue | From enqueue of a complete request until the scheduler takes it to resume http/receive |
| decode | RBel request record creation from the received list |
| dispatch | Middleware, route matching, any handler and return through middleware |
| handler | Matched handler, including pack calls and response construction |
| encode | Host conversion of the response list to HTTP, including text validation and framing checks |

**Handler is inside dispatch.** Do not add them together. Dispatch minus
handler approximates routing and middleware time, including probe overhead.
An unmatched route has no handler sample. Transport failures before dispatch
have no timing fields.

The library takes monotonic microsecond stamps using `(rbel/trace '(stamp))`
on the evaluator thread. Subtract stamps on that thread only. This operation
does not start a full function profile or disable compiled paths. The intervals
include scheduling interruptions and the cost of entering and leaving the
measured work. They exclude time between probes. Queue excludes socket reads,
host request conversion and the time from dequeue through evaluator resumption.
The host takes monotonic stamps around response conversion only.
Socket writes, nginx, TLS and the network are
outside these metrics. Delivery and browser rendering finish after headers
are sent. Compare off and on using a separate end-to-end measurement.

Run `bash tests/compare.sh /path/to/Metal-CEO.html` before deployment with
port 18765 free. It uses the same executable and demo documents in four
runs (off, on, on, off), discards warmups and reports curl loopback time
to first byte for 100 root and 20 prototype GETs per mode. This includes a TCP connection per
request. Repeat on the deployment machine before drawing conclusions.
