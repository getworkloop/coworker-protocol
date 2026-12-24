# CWR conversations in TypeScript

[Open a conversation](intent.rbel.md), send a message and observe replies
from TypeScript. Each workspace keeps its own [CWR instance](mod.ts),
[async RBel evaluator](../../../rbel/integrations/typescript/README.md)
and subprocess host.

Rebuild the [Wasm module](../../../rbel/integrations/typescript/README.md#build-and-verify)
when upgrading. CWR uses `evalList` to read references, messages and receipts
directly from RBel. The adapter restores empty text fields and leaves a
missing reply reference as `null`.

```ts
import { now } from "../../../rbel/integrations/typescript/mod.ts";
import { formatTime } from "./clock.ts";
import { CWR } from "./mod.ts";

// Supply a compiled Wasm module, a map of source paths to text, and
// a host authorized to run the Codex app server. See live.ts.
const runtime = await CWR.create(wasm, { sources, capabilities: { subprocess, now, "format-time": formatTime } });
try {
  const chat = await runtime.loadPack("areas/cwr/scenarios/hello-assistant.rbel.md", "hello");
  const reader = chat.events().getReader();
  try {
    const receipt = await chat.sendMessage("Hello!");
    console.log(receipt.messageRef, (await reader.read()).value);
    await receipt.completion;
    console.log((await reader.read()).value);
  } finally {
    await reader.cancel();
  }
} finally {
  await runtime.close();
}
```

## What the pack provides

Load one trusted scenario document per runtime. Like [Hello Assistant](../../scenarios/hello-assistant.rbel.md),
it must bind `graph`, `session` and `conversation` under the supplied namespace.
The session selects the person and grants. The runtime calls CWR's
`admit--prompt` with the default recipient. To use `createConversation()`,
provide the graph's `conversations` collection. Use `openConversation()` for
the initial conversation or pass a reference returned by this runtime to
retrieve a handle. References are graph, resource kind and checkpoint tuples.
Keep them scoped to the workspace.

## Delivery

- `readMessages()` reads the ordered history from CWR. Each message includes
  its own reference, conversation reference, author, text and nullable reply link.
- `events()` subscribes immediately. Each stream gets new messages from sends
  through this handle, in commit order, starting with the admitted post. There is no
  history replay, polling for external changes or token streaming.
- `sendMessage(text)` passes text as data. Admission errors reject the call.
  On success the receipt includes `conversationRef`, `messageRef`, the committed
  `message` and a `completion` promise. The latter resolves to the reply or
  rejects on dispatch failure. The person's post remains visible on failure.
  Use one delivery path for rendering so events and receipts do not duplicate rows.
  During dispatch, reads of this conversation use the authorized history snapshot
  taken at admission because the evaluator may be suspended in the provider.
- Operations run sequentially within a workspace. Cancel unused readers to
  release queued messages. Closing the runtime ends streams and disposes
  of the evaluator and its host resources. Reopening starts fresh.

## Try the clock

Include `areas/cwr/adapters/software.rbel.md` in the source map alongside
the model adapters. Register both `now` and the
[time-zone formatter](clock.ts) as shown above. Durable conversations
supply `now` by default for message timestamps. Passing a custom `now`
overrides that clock for both messages and actions.
Ask “What time is it in Tokyo?” The model can use `cwr_list_actions` and then
`cwr_invoke_action` with `{"address":"@clock--get--time","input":{"timezone":"Asia/Tokyo"}}`.
Only the assistant's explicit reply appears as a new conversation message.

The [action discovery API](../../../../projects/cwr-action-discovery/INTENT.md)
supports one declared software action per integration. The caller needs the
action grant even when it already knows the address. The software handler
runs synchronously under its own execution grants.

## Verify

Build Wasm following the RBel guide above. Run from the repository root with
a runtime supporting WebAssembly JavaScript Promise Integration.

```sh
export RBEL_WASM="$HOME/.cache/rbel/rbel-typescript.wasm"
C=areas/cwr/integrations/typescript
node "$C/test.ts"
deno test --allow-env=RBEL_WASM --allow-read=areas/cwr,"$RBEL_WASM" "$C/test.ts"
```

The [offline tests](test.ts) substitute a local model function and exercise the
real CWR graph. The [live check](live.ts) uses a signed-in Codex CLI and
the unchanged scenario. It sends two prompts and checks recall, authorship,
reply links and agreement with a fresh history read.

```sh
deno run --allow-env=RBEL_WASM --allow-read=areas/cwr,"$RBEL_WASM" \
  --allow-run=codex,/Applications/ChatGPT.app/Contents/Resources/codex-cli/bin/codex \
  "$C/live.ts"
```

## Reopen a local assistant

Use a Wasm build from this revision. Include the sources for
`projects/rbel-log/log.rbel.md`, `areas/cwr/adapters/graph-log.rbel.md` and
`areas/cwr/adapters/local-prompts.rbel.md` alongside Hello Assistant.
Supply `capabilities.log` from [sqliteLog](../../../rbel/integrations/typescript/log.ts)
and a nonempty `logRevision`. Change the revision when the setup, grants or
pack change. Use one writer per file. A stale writer must reopen the graph.

With `paused: true`, load the pack, attach listeners to `runtime.conversations`,
restore the original request IDs from `runtime.admissions`, then call
`runtime.resume()`. Use `sendMessage(text, requestId, metadata)` to carry a
stable request ID and optional string identifying the original input.
The runtime passes the three strings to RBel in one `evalText` call. The post
and pending response share a single append. Repeating that request returns
the original receipt. Reusing the ID with different text or metadata fails,
including after a restart. See [the restart test](recovery_test.ts).

The host may run a pending provider again after interruption. A committed
reply prevents another dispatch. Reconcile any external effects independently
before using this recovery strategy for tools with side effects.
