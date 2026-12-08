# RBel continuation host spike

This experiment tests whether an RBel continuation can return control to a JavaScript host and resume after an asynchronous result. It uses a persistent evaluator and deliberately small WASI stubs. It is not a production host or a CWR integration.

## Run

From the repository root in the development shell:

```sh
RBEL_WASM=/tmp/rbel-async-spike.wasm sh areas/rbel/python-integration/build-wasm.sh
node experiments/async-host/continuation-node.mjs
cp /tmp/rbel-async-spike.wasm experiments/async-host/rbel-async-spike.wasm
npx wrangler dev --local --port 8791 --config experiments/async-host/wrangler.toml
```

Request `http://127.0.0.1:8791/` while Wrangler is running. The Wasm file and Wrangler state are generated locally and excluded from version control.

## Observed

In Node and local Workers, the probe calls the real `rbel/capability` primitive with an HTTP request. The Wasm host callback returns the request immediately; RBel captures a continuation and returns it to JavaScript. JavaScript fetches a local HTTP endpoint, then resumes RBel with the response. A failed fetch is also delivered on resume. Both environments returned 42 for the successful request and reported the failure.

This does not suspend the capability primitive itself: its callback has already returned before RBel yields. The probe uses an explicit continuation and a hand-written request convention. It does not yet exercise CWR adapters, cancellation, concurrent calls, or production Workers.

RBel's existing `rbel/read-line` directly owns buffered stream state in Rust. Its implementation maintains a stream handle, partial UTF-8 lines, and read mode; it performs file or pipe reads inside the primitive. The same wrapper cannot suspend that operation without changing where its reads occur. A representative real file-stream conversion remains to be implemented before estimating the broader migration.

## File-stream baseline

Run `node --disable-warning=ExperimentalWarning experiments/async-host/file-stream-node.mjs` from the repository root. Node's WASI host preopens this directory; RBel opens the fixture with `ops` and calls its existing `rbel/read-line` three times. It returns two lines and the EOF representation (an empty string). This is an actual file and RBel stream, but the WASI operations are synchronous. Workers have not been tested with this file path.

## Primitive-dispatch experiment

After building the Wasm artifact above, run:

```sh
node experiments/async-host/primitive-node.mjs
```

The control prints `CONTROL_RESULT 42`, then the capability expression currently hangs; interrupt it after a suitable timeout. The implementation under investigation is `spike_primitive_host_new` and `spike_host_resume` in `coworkers/rbel-bootstrap/wasm_host.rs`.

An experimental interpreter-dispatch override is in progress. Its initial setup failed on an unsupported bootstrap form; the revised host initializes and evaluates a literal, but the capability request consumed about one CPU core and did not return within a five-minute test-harness limit. RBel reported no timeout or error; the harness stopped the process. It has not established primitive suspension and is isolated behind a separate spike constructor. The earlier continuation probe remains functional.

The evaluator ABI and WASI stubs are experimental. The continuation probe's stubs do not provide filesystem or subprocess access.

## CPU profile

The [captured CPU profile](2026-12-08-async-capability-node.cpuprofile) is included for inspection.

Run `node experiments/async-host/profile-node.mjs` after building the Wasm artifact. It starts a separate Node inspector session, samples for 15 seconds, and writes `/tmp/rbel-primitive.cpuprofile`. The file can be opened in a V8-compatible CPU profile viewer.

On Node 26.12.0, one 15-second profile recorded 12,010 samples. Aggregated self samples included `Evaluator::run_machine` (2,385), `Value` drop glue (1,192), `Evaluator::lookup_symbol` (1,146), `Evaluator::try_native_expression` (973), and `read_list_into` (870). The profile includes startup and the control expression as well as the capability call. It identifies evaluator activity, but does not establish whether the dispatch override loops or runs slowly.
