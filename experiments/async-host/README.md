# RBel continuation host spike

This experiment tests whether an RBel continuation can return control to a JavaScript host and resume after an asynchronous result. It uses a persistent evaluator and deliberately small WASI stubs. It is not a production host or a CWR integration.

## Run

To change Worker settings, edit [the RBel configuration](../../config/wrangler.rbel.md) and run `rbel config/wrangler.rbel.md` from the repository root. The generated `wrangler.toml` is checked in.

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

The Node probe yields an HTTP request through the evaluator, fetches the response, and resumes the original expression to 42. The same probe has passed in local Workers. Run the additional lifecycle and calling-convention checks with:

```sh
node experiments/async-host/dispatch-node.mjs
node experiments/async-host/dispatch-http-node.mjs
```

The Node lifecycle probe also reads the real OpenResponses adapter code block, installs its definition, checks the yielded CWR HTTP request, and resumes it with a structured response. This checks the adapter source with a simulated host response; it does not exercise the RBel document loader or an external model provider.

The experimental async host intercepts calls to the original bundled primitive dispatcher in the reference evaluator. It saves the Bel expression stack, result stack, and machine state without rebinding the dispatcher. On resume it decodes the host's JSON response and continues with the saved state. Capability references saved before evaluation, calls through higher-order functions and apply, two sequential yields, a map callback, after, and a cooperative thread are covered by the probe. The HTTP probe performs two local requests in Node and local Workers, returns 83, and checks that an intervening side effect runs once. The public planner declines these examples, and the reference evaluator continues to use compiled closures.

The host exposes pending-state inspection, error delivery, and a way to retrieve an output after an undersized buffer. While a request or output is pending, another evaluation is rejected. A malformed JSON response leaves the request pending. The capability name and request follow the existing JSON bridge, including the existing nil default for omitted arguments. Hosts can read the nonzero request ID with `spike_host_request_id` and pass it to `spike_host_resume_checked` or `spike_host_resume_error_checked`. A response for an earlier request is rejected without consuming the current one. The original unchecked resume exports remain available for the earlier spike probes.

This is a single-pending-request Wasm spike. It has not yet established a general host contract, concurrent evaluations, cancellation, direct compiled capability calls, or asynchronous file and process streams. Output and yield status must be distinguished with the pending-state export.

The evaluator ABI and WASI stubs are experimental. The continuation probe's stubs do not provide filesystem or subprocess access.

## CPU profile

The [captured CPU profile](https://github.com/getworkloop/coworker-protocol/blob/b57f9285cc94490506b5ea952db8d0d26199a54f/experiments/async-host/2026-12-08-async-capability-node.cpuprofile) is included for inspection.

The profile was recorded on the earlier override at commit 307c643; it does not profile the current suspension mechanism. Its profiling script samples for 15 seconds and writes a V8-compatible CPU profile.

On Node 26.12.0, one 15-second profile recorded 12,010 samples. Aggregated self samples included `Evaluator::run_machine` (2,385), `Value` drop glue (1,192), `Evaluator::lookup_symbol` (1,146), `Evaluator::try_native_expression` (973), and `read_list_into` (870). The profile includes startup and the control expression as well as the capability call. It identifies evaluator activity, but does not establish whether the dispatch override loops or runs slowly.

## Continuation route investigation

The explicit continuation probe yields and resumes without rebinding applyprim.
A diagnostic build of PR head 307c643 returned 42 in Node after the local HTTP request.
The resumed expression declined the public planner and entered the bundled reference
evaluator. Instrumentation counted 1,380 successful compiled closure calls and
1,630 fallback closure calls. These counts cover parsing, evaluation, and JSON output,
and do not isolate the arithmetic frame. The instrumentation was applied to a temporary
source copy, with run_machine counting closure plan admissions and fallback executions
and evaluate_bel reporting public-plan admission.

The primitive-dispatch override changes the global binding revision and invalidates
compiled closure plans. The explicit continuation preserves compiler dependencies,
so the reference evaluator can still execute compiled closures.

The existing continuation probe requires the caller to capture the continuation and
escape explicitly. A transparent capability primitive needs an evaluator-owned
suspension point. Generated compiled code can call evaluator helpers synchronously,
so preserving only the outer VM frames may not preserve every active call. Trace nested
evaluation boundaries when designing the suspension mechanism.

The scoped capability probe binds a continuation-based wrapper lexically around
an unchanged nested arithmetic call. It yields a request to Node, waits for the
local HTTP response, and resumes to 42. Run it against the built bridge with
`node experiments/async-host/lexical-node.mjs /tmp/rbel-async-spike.wasm`.
The binding is local to the test expression. Callers outside that lexical scope
still use the existing synchronous primitive, and this probe does not establish
transparent suspension in arbitrary programs.
