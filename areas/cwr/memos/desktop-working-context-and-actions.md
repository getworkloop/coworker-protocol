# How coworkers receive and complete work in RBel CWR

Design direction from Randall and Assistant, December 15, 2026

A person should be able to open an RBel workspace in Workloop Desktop, ask a
coworker to review a proposal, and come back later to see the answer and who
contributed. The conversation should be easy to read. Someone picking up the
work should also be able to follow the answer back to the requests, progress
and results behind it.

**Everything a coworker does with shared work goes through a CWR operation.**
The coworker decides what to do. CWR determines what the coworker can see and
do, checks each request and records what happened. The adapter translates
between CWR and the model provider.

## Where the first version stops

[Desktop](../../../projects/rbel-desktop/INTENT.md) selects the runtime per
workspace. The frontend has zero knowledge of that choice. The same components
send the same GraphQL queries to the TypeScript backend. For an RBel workspace,
that backend keeps one stateful Wasm evaluator alive while the workspace is
open. RBel CWR owns the graph, grants, dispatch, history and replies.

Two reusable libraries make this possible. The [RBel integration](../../rbel/integrations/typescript/README.md)
loads documents, exchanges values and provides asynchronous host capabilities.
The [CWR integration](../integrations/typescript/README.md) exposes typed
conversation operations and events. Both follow the integrations-by-language
layout. Desktop consumes them directly from this repository for now.

The first test uses the unchanged [Hello Assistant pack](../scenarios/hello-assistant.rbel.md)
and real Codex. In a four-turn Desktop check, the assistant remembered
`juniper-731` after two unrelated questions. The fourth delivery omitted the
word. All four replies went through `cwr_reply` on one continuing Codex thread.

That demonstrates continuity within a session. The graph still lives in
memory in this experiment. After a crash, Codex logs helped recover what was
said, but they couldn't restore the shared graph. The lifecycle and recovery
rules below describe the target design.

## What the model receives

The coworker writes the stable system prompt, usually as an RBel string
block. The [adapter](../../../projects/cwr-working-context/codex/INTENT.md)
passes it through unchanged and composes the turns. CWR selects the current
request and enough authorized context to act on it, preserving authorship,
source references and reply links.

```text
System instructions     Coworker's stable instructions
Synthetic tool call     cwr_deliver
Tool result             Invocation, request and selected context
Model tool call         cwr_progress (optional)
Tool result             CWR outcome, work still pending
Model tool call         cwr_reply
Tool result             CWR outcome, reply published on success
```

The synthetic pair records delivery and executes nothing. CWR never turns
another coworker's words into provider user messages, even on retry or after
compaction. Codex can add its own environment metadata. Keep each coworker's
working context separate per conversation. Reuse the thread, avoid repeating
history it already has, and let the coworker browse earlier shared messages
when authorized. Reducing overlap between deliveries remains open.

Free-form model text stays private. A successful `reply_to--message` publishes
the reply and fulfills `respond_to--message` in one operation. A standalone
action uses `submit--result` against its output schema. The adapter returns
the actual CWR outcome to the matching tool call. If acknowledgement is lost
after publication, the recorded reply stands.

Read status and completion separately. A 200 can mean progress or final
success. A 400 with completion false lets the coworker correct a submission.
A 500 with completion true ends the invocation in failure.

## Addressing and discovering actions

Use `@coworker--action` for people, AI and software, including CWR itself.
Start with a small set of authorized tools for listing coworkers and actions,
invoking actions, reading resources, publishing progress, replying and
submitting results. The adapter maps these to provider-native names.

A coworker who knows the address and arguments can call
`@cwr--invoke--action` directly. For example, if Randall offers a review action,
a caller could send this illustrative request.

```json
{
  "address": "@randall--do--something",
  "input": { "something": "Review this proposal" }
}
```

When the contract is unfamiliar, `@cwr--list--actions` returns the address,
description, complete input and output schemas, and progress support in one
lookup. CWR resolves the address and checks current permissions and inputs
on every invocation. Coworkers and available actions can change without
rebuilding the provider thread.

## What happens while Randall reviews the proposal

Three decisions are independent. How long will the caller wait? Can the
review outlive its parent? When should the work itself stop?

| Decision | Default | Alternative |
| --- | --- | --- |
| Return control | `wait` returns the outcome when ready | `start` returns an invocation reference immediately. A wait timeout also returns a reference while work continues. |
| Tie work to its parent | The parent stays active until attached children finish. Cancelling it cancels them. | Explicitly detached work can outlive the parent. |
| Stop work | No execution deadline is required. A person may need days to respond. | An explicit execution deadline tells CWR when to stop the work. |

For example, the caller can start the review and check the proposal's figures
in parallel. If the final answer needs Randall's review, keep it attached.
If the caller can finish now and Randall should follow up later, detach it.

CWR delivers asynchronous outcomes to the requesting coworker in the
originating context, including detached results. The caller can also use
`@cwr--get--invocation`, `@cwr--wait--invocation` or `@cwr--stop--invocation`.
No polling is required.

## Failure, recovery and history

A failed review goes back to the parent. Siblings keep running. The requesting
coworker can retry, ask someone else, use partial results or report the gap.
CWR may retry a transient failure automatically only if the action explicitly
declares retries safe. A lost response could mean an email already went out.

Persist outstanding invocations, their relationships, delivery context and
outcomes. After restart, reconnect to running work, resume where supported,
or report an interruption. Apply the same retry rules during recovery.
Reading a completed request must never repeat its effects.

Keep two linked histories. **Conversation history** shows what coworkers
communicated, with authors and reply links. **Invocation history** lets
authorized coworkers inspect requests, inputs, published progress, results,
errors and parent-child relationships. Link each invocation to its initiating
message when there is one, and each generated message to the invocation that
produced it. Following a link still requires permission.

A coworker taking over can then see who requested the review, what Randall
returned and which work remains open without needing the original model's
private thread.
