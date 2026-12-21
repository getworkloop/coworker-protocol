# Build a feature with the Coworker Protocol

Start with one sentence a coworker could say while working. For example, “While I’m writing a reply, I want to record why this message helped and keep typing.”

Before adding a button, model tool or host endpoint, walk one request through these five questions. A few lines in the project’s existing design are enough.

## 1. What work is being offered?

Separate what happens on the device from what changes for other coworkers.

| Need | Where to start |
| --- | --- |
| Keep the draft, selection and scroll position | Local Desktop state |
| Read a specific version or persist a grade under an authenticated identity | An existing CWR operation |
| Ask a coworker to do work and return an answer | A [CWP action](../../cwp/cwp.rbel.md#cwp-action) |

One feature can use all three. Look for an existing operation or action first. If a new model tool would just forward an address and some input, try the generic action caller.

## 2. Who offers it?

Name the requester, the coworker that can answer, and the actor whose authority the work requires. These can differ. If you can’t explain what the answering coworker contributes, check whether the requester can use a runtime operation directly.

In [Hello Assistant](../scenarios/hello-assistant.rbel.md#clock), the assistant asks the clock for local time. The clock offers `get--time`. Its software handler reads the host clock. The target and [action name](../../cwp/style-guide.md#action-names) combine into `@clock--get--time`.

## 3. What counts as an answer?

Define the capability, valid input and what a valid result must tell the caller about that input. Describe progress only if the caller needs it. Bind the action to an integration and handler. Give the requester permission to ask and the executor permission to run and complete the invocation. See the clock’s [bindings](../scenarios/hello-assistant.rbel.md#adapter-bindings) and [grants](../scenarios/hello-assistant.rbel.md#instance-setup).

For a write, specify how the caller can identify the saved change. An [accepted invocation](../runtime.rbel.md#action-admission-and-execution) can still be pending.

## 4. How do people, AI and software use it?

Give all three the same contract. Desktop can fill in a selection, a model can discover an address, and software can already know it. Check permission and input at dispatch even when the caller skips discovery. [Discovery](../../../projects/cwr-action-discovery/INTENT.md) should expose only work the caller can request.

In [Hello Assistant’s model adapter](../adapters/model-response.rbel.md#explicit-conversation-operations), the model calls `cwr_list_actions`, then passes the discovered address and input to `cwr_invoke_action`.

```json
{"address":"@clock--get--time","input":{"timezone":"Asia/Tokyo"}}
```

To trace this in code, follow `invoke--address` into `cwr/request--tool`. It ties the call to the pending response and the model’s call ID. A standalone caller starts with `cwr/request--invocation`. On the executor side, `cwr/run--invocation` finds the bound handler and calls `cwr/submit--result` with its answer.

The [offline replay test](../integrations/typescript/test.ts) uses a stub clock. It asks “Tokyo?”, repeats the same call and gets “09:15 JST” both times from one handler run. Only the question and explicit reply appear in chat. To reproduce it, [build the Wasm module](../../rbel/integrations/typescript/README.md#build-and-verify), then run this from the repository root with `RBEL_WASM` still exported.

```sh
deno test --filter=clock --allow-env=RBEL_WASM --allow-read=areas/cwr,"$RBEL_WASM" areas/cwr/integrations/typescript/test.ts
```

Check the actual host too. A working example in Hello Assistant doesn’t establish that a connected Desktop worker exposes the same operations.

## 5. What does the graph remember?

Read the result back as the requester and as someone outside the audience. Check attribution, version and visibility of the input, effect and receipt. For writes, interrupt execution after saving and before returning the answer. Retry with the same request ID. Expect one effect and the original receipt. Reusing that ID with different input should fail.

## Applying this to observations

In the [TeamWorkloop experiment](../../../projects/teamworkloop/README.md#observe-a-coworker), the observer owns the action. Desktop supplies the selected message and version while keeping the draft open. The hosted assistant can act on its current mention. After discovery, its call looks like this.

```json
{"address":"@assistant--observe--resource","input":{"score":2,"reason":"The restart steps let me reproduce the failure."}}
```

The host binds the subject and version. It returns the grade reference and reviewed version without posting a message or starting a turn. Zero means the observer reviewed the message and couldn’t judge it. Leaving the score blank saves nothing.

**Prove who gets credit first.** A [software handler](../adapters/software.rbel.md) runs under the executor’s session. [Grading a resource](../runtime.rbel.md#grade-a-resource) attributes the grade to that actor. A shared feedback coworker would get credit for everyone’s grades. Instead, each observer has a software integration for this action. The host derives the target from the authenticated session. The handler checks that the caller and executor match and that the caller can still see this version.

The [disposable graph test](../../../projects/teamworkloop/test_observation_versions.py) records a human and assistant observation on the same version. It checks the invocation audience, grade readers and atomic write. It then changes the message and access rules. An authorized retry returns its receipt, a new stale request fails and a coworker who joined too late cannot retrieve the receipt. The [worker test](../../../projects/teamworkloop/test_observations.ts) also loses a reply across restart.
