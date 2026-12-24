# Resume RBel after an HTTP request

Node and the local Cloudflare Worker use the [TypeScript host](../../areas/rbel/integrations/typescript/README.md).
WebAssembly JavaScript Promise Integration (JSPI) suspends the evaluator
while the host waits for HTTP. The host returns the response text and
RBel continues at the call site.

The [shared example](continuation-shared.mjs) fetches 41 twice and increments
a counter between requests. It checks that the first calculation gives 42,
the total is 83 and the counter is still 1 after a missing capability and a rejected call.
It also checks an immediate reply.
The public result keeps the request URL, 42 and the error name.

## Run locally

From the repository root, use Node 24 with JSPI enabled.

```sh
export RBEL_WASM=/tmp/rbel-async-spike.wasm
sh areas/rbel/integrations/typescript/build-wasm.sh
node --experimental-wasm-jspi experiments/async-host/continuation-node.mjs
node --experimental-wasm-jspi --test areas/rbel/integrations/typescript/test.ts
```

The [embedding tests](../../areas/rbel/integrations/typescript/test.ts) cover
callbacks, overlapping evaluations, recovery after failure, large replies
and an OpenResponses call with a scripted HTTP host.

To try the Worker with the same module, run these commands in that shell.

```sh
cp "$RBEL_WASM" experiments/async-host/rbel-async-spike.wasm
(cd experiments/async-host && npx wrangler dev --local --port 8791)
```

Open `http://127.0.0.1:8791/`. The Worker serves its own `/value` endpoint.
The local runtime must expose `WebAssembly.Suspending` and
`WebAssembly.promising`. To change the Worker settings, edit the
[RBel configuration](../../config/wrangler.rbel.md) and run
`rbel config/wrangler.rbel.md` from the repository root.

## Check file stream state

Run `node --disable-warning=ExperimentalWarning experiments/async-host/file-stream-node.mjs`
from the repository root. Node grants WASI access to the fixture directory.
Three calls through the same evaluator read the first line, second line
and end of file. This file test uses synchronous WASI reads.

## Earlier experiments

The [earlier prototypes](https://github.com/getworkloop/coworker-protocol/tree/9c741053/experiments/async-host)
tested explicit continuations, lexical wrappers and interception of the
primitive dispatcher. Their experimental `spike_*` exports have been removed.
Each JSPI call receives its own promise, so callers no longer hold a
request ID or submit a separate resume command.
