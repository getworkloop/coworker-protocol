# Embed RBel in TypeScript

Load RBel documents from TypeScript and keep their state between calls.
For example, you can open a conversation when the program loads and read
it again when the user returns.

Supply a map of root-relative paths to UTF-8 source strings. RBel resolves
nested imports and bundled bindings such as `~cwr`. If a document is missing,
the error includes its resolved path. See [how sessions isolate workspace
state](intent.rbel.md).

The browser and TypeScript hosts call `rbel_enable_text_sources` before the
first load when the module exports it. Each `read-source` key and file is a
single UTF-8 field prefixed with `s`. An empty file has just the prefix.
A directory maps to `null` and has zero reply bytes. Missing paths return an error. A successful
`rbel_load` returns zero bytes. Earlier modules and hosts keep the JSON format.
The browser limits each prefixed file to 1 MiB. The TypeScript embedding
retains larger replies until Wasm copies them.

## Build and verify

From the repository root with Python 3 and Rust's `wasm32-wasip1` target available, run these commands. The [build script](build-wasm.rbel.md) writes the module outside the checkout.

```sh
export RBEL_WASM="$HOME/.cache/rbel/rbel-typescript.wasm"
sh areas/rbel/integrations/typescript/build-wasm.sh
node areas/rbel/integrations/typescript/test.ts
deno test --allow-env=RBEL_WASM --allow-read=areas/cwr,"$RBEL_WASM" areas/rbel/integrations/typescript/test.ts
```

The [tests](test.ts) use Node with native TypeScript support or Deno. They load [Hello Assistant](../../../cwr/scenarios/hello-assistant.rbel.md), read its conversation twice and leave Codex stopped.

## Use a session

```ts
import { RBel } from "./mod.ts";

const module = await WebAssembly.compile(bytes);
const vm = await RBel.create(module, sources);
try {
  vm.load("areas/cwr/scenarios/hello-assistant.rbel.md");
  const ref = vm.evalList("hello/conversation"); // ["hello-graph", "conversation", 1]
  const ready = vm.eval("(~= hello/conversation nil)");
  const echoed = vm.evalText("(function (text) text)", 'She said "hello".');
  const greeting = vm.evalText(
    "(function (name suffix) (append name suffix))",
    "Ada",
    "!",
  ); // "Ada!"
} finally {
  vm.close();
}
```

Supply the compiled bridge bytes and source map as in the tests. Each load starts from the map root and adds definitions to the same evaluator. Evaluation and loading are synchronous. Closing releases the instance reference and rejects further calls.

Pass trusted code to `eval` and the receiver of `evalText`. Every string after
the receiver travels as a separate UTF-8 argument. Quotes, newlines and empty
strings stay inside their argument. Rebuild the Wasm module to pass multiple
arguments. Multi-argument calls reject unpaired UTF-16 surrogates before
encoding. Single-argument calls still work with earlier modules.

Use `evalList` to read an ordinary RBel list directly from Wasm. Pass a trusted
expression or a trusted receiver followed by text arguments, as in
`vm.evalList("(function (name) (list 'hello name))", "Ada")`. Rebuild the
Wasm module before using this method.

The result can contain nested lists, UTF-8 text, symbol names and JavaScript
safe integers. At the top level, `nil` means an empty list. Within a list it
becomes `null`. RBel also represents empty text as `nil`, so callers that know
a field holds text can restore it with `field ?? ""`.

The TypeScript host calls `rbel_enable_text_results` when available.
`eval` and `evalText` then return text as an `s` followed by UTF-8 bytes.
A lone `s` means empty text. Other values and older client or module
combinations keep their JSON encoding. Host errors must fit in 1 MiB.
For larger successful results, the host takes ownership of the output and releases it
after decoding. The library never reruns an operation to retrieve its result.

## Run an asynchronous host

Pass a capabilities object to opt into asynchronous calls. The engine needs
WebAssembly JavaScript Promise Integration (JSPI). The tests use Deno 2.9.8
and Node 26.12.0. The process implementation uses Deno.

```ts
import { RBel } from "./mod.ts";
import { denoSubprocessHost } from "./deno_subprocess.ts";

const subprocess = denoSubprocessHost((program, args) =>
  program === "codex" && args.length === 1 && args[0] === "app-server"
);
const vm = await RBel.create(module, { sources, capabilities: { subprocess } });
try {
  await vm.load("areas/cwr/scenarios/hello-assistant.rbel.md");
  console.log(await vm.evalText("hello/say", "Hello!"));
  await vm.eval("(do (hello/stop) t)");
} finally {
  await vm.close();
}
```

Create a separate host per session. Only grant it to trusted programs.
The launch predicate checks the executable and argument list. The child
inherits the working directory and environment, and receives the authority
of the selected program. The evaluator also exposes registered capabilities
to direct `rbel/capability` calls. A pack can check for a registered handler
with `(rbel/capability "has-capability" "now")`, which returns `"available"`
or `"missing"` without calling the handler.

The TypeScript host opts into `rbel_enable_text_calls` when Wasm supports
it. A single text argument and a text answer each cross the bridge as
`s` followed by UTF-8 bytes. This includes empty text. A handler that
returns a number or an object still uses JSON for that answer. Earlier
hosts and modules keep using JSON for single arguments.

With capabilities enabled, await each operation before starting another.
Overlapping evaluations fail with a busy error. Closing the session kills
remaining children, releases pipes and waits for exit. A pending read may
finish with EOF or an error during shutdown.

The [Wasm implementation](../../../../coworkers/rbel-bootstrap/hosted_subprocess.rs)
uses the existing RBel process and stream values. It supports launch with
piped or inherited channels, status, kill, wait, timed line reads, text
writes and close. A completed line includes its newline. Deadlines stay in
the evaluator. The [Deno host](deno_subprocess.ts) keeps a single pending
read or exit promise and returns control to Bel at most 25 ms into each
wait, subject to host scheduling. Other runnable Bel threads can then run.
Keep waits outside atomic sections such as the right hand side of `set`.
This is cooperative scheduling. CPU work and writes under backpressure
can still delay other threads.

Rebuild Wasm with the matching TypeScript bridge. Subprocess calls use
lists of UTF-8 strings. The host returns each line in a one-item list
and sends status words separately. If a child writes `eof` and exits
without a newline, the first read returns `"eof"` and the next returns
`nil`. The bridge can resize its buffer for a completed reply without
repeating the read. The host cancels the pipe if a line exceeds 1 MiB
of UTF-8, even when the reader has already timed out.

## Verify the process host

After building as above, run the [scripted tests](subprocess_test.ts) on
a Unix host. These use only /bin/cat and require no model access.

```sh
deno test --allow-env=RBEL_WASM --allow-read=areas/cwr,"$RBEL_WASM" \
  --allow-run=/bin/cat areas/rbel/integrations/typescript/subprocess_test.ts
```

The optional [live check](live.ts) uses a signed-in Codex installation
and makes two real model calls. It checks recall, one continuing thread, paired synthetic deliveries, empty turn inputs,
server reuse and shutdown. Allow several minutes for completion.

```sh
deno run --allow-env=RBEL_WASM --allow-read=areas/cwr,"$RBEL_WASM" \
  --allow-run=codex,/Applications/ChatGPT.app/Contents/Resources/codex-cli/bin/codex \
  areas/rbel/integrations/typescript/live.ts
```

See [Hosting Hello Assistant](../../../cwr/scenarios/hello-assistant-host.md) for the process and stream behavior the adapter expects.

## Read the wall clock

Register `capabilities: { now }` with the `now` export from this module.
In RBel, `(rbel/now)` returns Unix milliseconds as an integer. For a
repeatable test use `capabilities: { now: () => "1700000000123" }`.
The host receives `"milliseconds"` and returns decimal text. Granting
clock access alone does not register a time-zone formatter.

## Open a local log

Register `capabilities: { log: sqliteLog(path) }` using [sqliteLog](log.ts)
and load [the codec](../../../../projects/rbel-log/log.rbel.md) in the VM.
Rebuild Wasm and update the TypeScript bridge and codec together.
A nonempty RBel list of text arguments such as `("read" "0")` reaches the
handler as an array of strings. The bridge transfers length-prefixed UTF-8
fields directly. The handler can return text, a list of text, or `null`
for no result. A read returns the cursor and encoded entry together.
Only the entry uses the saved JSON format.

Give each trusted graph its own SQLite file. The native log host can open
the same file. Close the VM to release the database and stop waiting readers.

## Sandboxes

Use [sandbox.rbel.md](../../sandbox.rbel.md) when a trusted parent wants to
compare answers from fresh children. Register [sandboxRunner](sandbox.ts)
once per parent. The host copies the program registry and named input
arrays at registration. Each receiver is a trusted RBel function expression.
Named snapshots supply text arguments. For one native input, opt in per
program with a positive `maxInputBytes` and use `sandbox/with-data`.
The empty input name is reserved. Enable `datums: true` on the parent
and rebuild both Wasm modules to install the native `read-datum` and
`write-datum` codecs. The runner enables them on each child.

```ts
import { RBel } from "./mod.ts";
import { sandboxRunner } from "./sandbox.ts";

// Supply a compiled module and the text of areas/rbel/sandbox.rbel.md.
const run = sandboxRunner(module, new Map([["echo", {
  receiver: "(fn (x) x)",
  inputs: new Map([["sample", ["hello"] as const]]),
  maxInputBytes: 128,
}]]), { launches: 3, maxBytes: 64, maxSteps: 1_000_000 });
const parent = await RBel.create(module, {
  datums: true,
  sources: new Map([["sandbox.rbel.md", libraryText]]),
  capabilities: { "sandbox/run": run },
});
try {
  await parent.load("sandbox.rbel.md");
  console.log(await parent.evalList(
    "(sandbox/inspect (sandbox/run (sandbox/new 'sample nil 64) 'echo))",
  )); // ["ok", "hello"]
  console.log(await parent.evalList(
    "(sandbox/inspect (sandbox/run (sandbox/with-data '(score 42) nil 64) 'echo))",
  )); // ["ok", ["score", 42]]
} finally {
  await parent.close();
}
```

Each program can supply a map of source documents to load in order and a
map of allowed grants. Only requested, registered callbacks are installed.
The host retains ownership of callbacks and must close any shared resources.
A callback can change external state. Closing a child cannot roll that back.

RBel replies start with a symbol. Check it before using the second field.
The data codec copies symbols, text, exact integers and ordinary proper
lists up to 120 levels deep. Empty text and the empty list share RBel's
`nil`. Functions and noninteger numbers cannot cross this boundary.
JavaScript's `evalList` presents symbols as strings and accepts safe integers.
To preserve the distinction and larger integers, inspect inside RBel or
return `(rbel/capability 'write-datum value)` to JavaScript.
An `ok` carries the answer. Other statuses are `denied`, `missing-input`,
`limit`, and `failed`. Rejected requests consume no launches. Each accepted
attempt counts, including failed evaluations and oversized answers.
The internal bridge uses two strings. The byte limit covers raw UTF-8
for nonempty text and the encoded datum for other values after evaluation.
The parent decodes only replies tagged `datum`. Use trusted code only.

### Evaluate a form selected at runtime

For controlled experiments, register `sandbox/eval` separately from
`sandbox/run`. This path has no program registry. Supply the bounded
child build from [Memory and deadlines](#memory-and-deadlines) and the
ordinary parent module. All host ceilings are mandatory.

```ts
import { RBel } from "./mod.ts";
import { sandboxEvaluator } from "./sandbox.ts";

const evaluate = sandboxEvaluator(childModule, {
  launches: 10, maxInputBytes: 4096, maxBytes: 512,
  maxSteps: 1_000_000, maxMemoryPages: 1024, timeoutMs: 3000,
});
const parent = await RBel.create(module, {
  datums: true,
  sources: new Map([["sandbox.rbel.md", libraryText]]),
  capabilities: { "sandbox/eval": evaluate },
});
try {
  await parent.load("sandbox.rbel.md");
  console.log(await parent.evalList(
    "(sandbox/eval (sandbox/new nil nil) '(map '(1 2 3) (fn (x) (* x x))))",
  )); // ["ok", [1, 4, 9]]
} finally {
  await parent.close();
}
```

When you expect a request, the host can call `await evaluate.prepare()`
during idle time. A true result means one unused worker is ready. It holds
its evaluator and memory until the next accepted request or close. Calling
prepare again while ready keeps that same worker. Always close the parent
(or `evaluate.close()` if using the capability directly).

Preparation has its own timeout using the host ceiling and consumes no
launch. It returns false on failure, during an active call or startup, or
when closed or out of launches. Requests arriving during startup cancel it
and run cold. Lower step or memory limits also force a cold start. The
request timer applies in either case. Each accepted call still consumes one
launch and the worker is terminated after that call. Preparation only helps
interactive latency when it can run ahead of demand.

The two-argument constructor takes limits and an empty grant list.
Limits are pairs such as `(steps 5000)`, `(timeout-ms 1000)` and
`(memory-mb 32)`. Omit a field to accept the host ceiling.
Use host settings for large numbers. The parent expression reader can
hit its depth limit on large decimal literals.
The host accepts one encoded form at a time. A launch creates a fresh worker
and evaluator with no application callbacks, documents or nested launcher.
Input and output limits count UTF-8 bytes of the encoded data.
Use `sandbox/eval-with` for a function form and an argument that must stay
data. The worker reads exactly one datum and evaluates it directly. It
never combines a supplied text string with a source template.

The [tests](sandbox_eval_test.ts) include generated variants of the
experiment 010 stopping rule. This is a prototype for trusted fixtures.
The worker shares the host process. The Wasm ceiling excludes JavaScript
memory, and encoding the form in the parent precedes worker startup.
Keep untrusted workloads disabled.

### Preview graph changes with one read grant

The [RBel parent](../../sandbox-preview.rbel.md) shows how a trusted caller
can review a child's proposal before touching local state. The
[fixture](sandbox_preview_test.ts) gives the child a single title lookup,
scoped by the host to the selected conversation. The child can return
`(send-message ...)` and `(set-title ...)` as data. It has no callback for
either action.

The parent checks the entire batch, retains the reviewed data as text and
can discard it. On approval it checks the target and revision again. The
fixture applies the change to a local value. Replaying the approval against
the updated value returns `stale`. A real service would have to authorize
and commit both operations against the expected revision atomically.

Use `maxCalls` to cap total grant invocations per launch. Zero allows
no calls. A request beyond the cap returns `(limit calls)` without
invoking that callback. Source loading, built-in codecs and capability
discovery are separate from this counter. Only register callbacks whose
effects are acceptable even when a later operation fails.

Each grant receives `(request, signal)`. The host aborts that launch's
`AbortSignal` on completion, failure, timeout or runner closure. Pass it to
cancellable work. Closing the owning parent closes the registered runner,
terminates its active workers and rejects further launches. In-process
callbacks must cooperate with cancellation. Register a fresh runner per
parent and avoid sharing callbacks with mutable state.

After building both modules as described below, run the full set from
the repository root.

```sh
deno test --allow-env=RBEL_WASM,RBEL_SANDBOX_WASM \
  --allow-read=areas/cwr,areas/rbel/sandbox.rbel.md,areas/rbel/sandbox-preview.rbel.md,areas/rbel/integrations/typescript,"$RBEL_WASM","$RBEL_SANDBOX_WASM" \
  areas/rbel/integrations/typescript/{sandbox_eval_test,sandbox_test,sandbox_memory_test,sandbox_preview_test,test}.ts
```

### Evaluator step budgets

Set `maxSteps` to a nonnegative safe integer. Omitting it preserves unlimited
evaluation. Zero stops before the first evaluator dispatch. Each child gets
its own counter. Loads, nested evaluations and the receiver share it, even
across asynchronous host replies. After the last permitted step, attempting
one more returns `["limit", "steps"]` and consumes the launch. Effects that
already happened remain visible.

One step is one dispatch in RBel's evaluator loop, the unit used by the
scheduler. A native primitive or optimized operation can perform substantial
work in a single step. Parsing, allocation and host work have no separate
charge. Steps alone cannot bound CPU time or memory. Compare counts only with
the same build, sources, inputs and host replies.

For a persistent async session, pass `maxSteps` to `RBel.create` alongside
`capabilities`. The limit lasts for the entire instance. Close it after
`StepLimitExceeded`. A requested limit requires a Wasm build with metering
exports. Older builds reject metered creation before running child code.

Run the [sandbox tests](sandbox_test.ts) from the repository root after building
the Wasm module as above.

```sh
deno test --allow-env=RBEL_WASM --allow-read=areas/cwr,areas/rbel/sandbox.rbel.md,areas/rbel/integrations/typescript,"$RBEL_WASM" areas/rbel/integrations/typescript/sandbox_test.ts
```

### Memory and deadlines

For a linear memory ceiling build a separate child module. Keep the parent
on the regular module. From the repository root run the following commands.

```sh
export RBEL_SANDBOX_WASM="$HOME/.cache/rbel/rbel-sandbox.wasm"
sh areas/rbel/integrations/typescript/build-sandbox.sh
deno test --allow-env=RBEL_SANDBOX_WASM --allow-read=areas/rbel/integrations/typescript,"$RBEL_SANDBOX_WASM" areas/rbel/integrations/typescript/sandbox_memory_test.ts
```

Compile that file with `WebAssembly.compile` and supply it as `childModule`.

```ts
const run = sandboxRunner(childModule, programs, {
  launches: 3, maxBytes: 1024, maxSteps: 1_000_000,
  maxMemoryPages: 512, timeoutMs: 3000,
});
```

Each child imports a fresh memory starting at 128 pages (8 MiB). The
engine enforces the configured maximum in 64 KiB pages, here 32 MiB.
Allow room for the runtime and transfer buffers. A failed Rust allocation
returns `["limit", "memory"]` and discards the instance. The cap excludes
JavaScript buffers, host callbacks, engine stacks and compiled code.
The regular module rejects a requested cap. The child build requires one.

With either module, setting `timeoutMs` runs each child in a disposable
Web Worker. The timer covers worker startup, message transfer, loads,
evaluation and waiting for capabilities. On expiry the host terminates the
worker, discards late replies and returns `["limit", "time"]`. Both limits
consume a launch. Omit the timeout to run in the caller. A deadline needs
a host with module workers and JSPI (tested in Deno), read access to
`sandbox_worker.ts` and its imports, and structured-cloneable callback
messages. Worker startup failure returns `["failed", "worker"]`.

Keep callbacks nonblocking. The parent event loop drives the timer.
Synchronous work there can delay termination, and callbacks already
started may continue after the child exits. Use trusted programs only.

### Process and capability contract

**Today.** Use trusted programs only. A launch gets a fresh evaluator and
private Wasm memory. The parent owns the launch allowance. A registered
program gets only the callbacks requested from its allowlist. Dynamic
evaluation gets none. Preparing an unused worker does not reuse a previous
child. Closing the runner stops admission and signals cancellation. Host
callbacks must cooperate and remain responsible for their own effects.

A step counts an evaluator dispatch, not a CPU instruction. Wasm charges
before dispatch across loads and resumes. The worker deadline and linear
memory ceiling cover different resources, as described above. Registered
runs can omit these limits. Dynamic evaluation requires all three.

**Contract for future pooled execution.** A logical process owns its
identity, generation, grants and budgets. A worker is an execution resource.
A trusted replica may keep private caches within one authority domain.
Changing domains requires a fresh or verifiably reset evaluator. Discard
poisoned evaluators. Exchange bounded data only, never live pairs, closures
or callback tokens.

* The sandbox owns Wasm `charge_step` in the `base.rs` loop. The scheduler
  owns the independently gated native reader deadline and the combined
  smoke test. Preserve both guards before turn suspension. Test zero fuel,
  resume and native expiry separately. A cooperative deadline cannot replace
  dispatch accounting. Keep time, memory and admission limits independent.
* Trusted CWR holds an immutable version pin for the authenticated process
  generation and job. A pin fixes data and confers no authority. Expose
  only approved queries returning bounded projections. Keep root selection,
  raw block reads, append and graph callbacks inside the trusted broker.
  Recheck current scope at dispatch and ordered delivery.
* On cancellation, revocation, expiry or exit, invalidate grants and waits
  immediately. Reject new work and ignore late replies, even after slot
  reuse. Release the broker pin on every terminal path. Charge outstanding
  work until reaped. In-flight borrows end on completion or abort. Releasing
  a pin need not reclaim the underlying arena.
* Treat child proposals as data. At commit the writer must recheck the
  authenticated generation, session, integration, grant, current policy and
  required state and configuration versions. Reject stale proposals.

The pool, snapshot broker and writer checks are separate integration work.

## Read a bound text asset

Use the [same pack](fixtures/read-text.rbel.md) on both hosts. Native RBel
accepts `rbel --resource html prototype.html pack.rbel.md`. In the browser,
supply the asset separately and map its logical ID to a root-relative key.

```ts
const vm = await RBel.create(module, new Map([
  ["pack.rbel.md", packText],
  ["assets/prototype.html", htmlText],
]), { resources: new Map([["html", "assets/prototype.html"]]) });
vm.load("pack.rbel.md");
const html = vm.eval("prototype-html");
vm.close();
```

For a per-document replacement, add
`overrides: new Map([["pack.rbel.md", new Map([["~prototype", "preview.html"]])]])`
and supply `preview.html` in the source map. Async hosts accept the same
two maps in their options. Wasm asks `resolve-resource` for a source key
using a single text field containing the owner, alias and ID separated by
NULs. A null reply means unresolved. Only a mapped key goes to `read-source`.
