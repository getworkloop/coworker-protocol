# Native RBel HTTP host

Build with `cargo build --release --locked` here and run
`target/release/rbel-http 8080 tests/count.rbel.md`. The program is a
trusted RBel document exporting `server/handle`. Its single argument is
text such as `GET /items?q=1`. Return UTF-8 text. GET and HEAD both run
the handler. Hyper sends status 200, the byte length, text/plain with
UTF-8 and no-store. HEAD omits the body. Other methods receive 405.
Headers and request bodies are not exposed.

The loopback listener accepts up to 32 concurrent HTTP/1 connections
with one request each, a 16 KiB read buffer limit and a five-second
connection deadline. A full 16-call queue returns 503. The scheduler
parks at `http/receive` until Hyper has parsed the request. Only the
fixed expression in src/main.rs is evaluated. A one-shot channel
links each result to its connection. A dropped receiver discards the
reply. Disconnecting cannot undo a handler's effects.

One evaluator handles requests serially and stays warm across successful
calls. A non-text result returns 500. An uncaught evaluation error returns
500 and reloads the document, losing in-memory state. The connection
deadline does not preempt application code. Use short, terminating handlers.

Run `bash tests/http.sh` after building. The fixture changes its response
on every call, including HEAD, and deliberately fails at /fail.
