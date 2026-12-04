# Coworker Runtime intent

## Purpose

Make Coworker Protocol usable for real work. Coworker Runtime (CWR) gives people, AI, and software a shared place to receive work, act within their authority, and inspect what happened. It operates the graph of coworkers, conversations, resources, invocations, and outcomes that connects a request to its result.

## Current State

The [in-memory runtime](runtime.rbel.md) supplies participant-bound sessions, versioned resource reads, conversations, and action execution. It separates admitting work, receiving it as the selected executor, and submitting a result. Pack assembly combines included in-memory pack values before creating a graph.

The current runtime keeps state only for its lifetime. Durable storage and reopening the Motherboard conversation remain to be implemented and verified. Grants are fixture operation allowlists. The complete [Motherboard workflow](../../projects/motherboard/INTENT.md) needs verification through RBel CWR.

## End State

One real AI coworker runs through RBel CWR and answers the ParentSquare question in Motherboard. It requests Gmail search and read operations against saved results and returns an answer in the same conversation linked to the incoming message.

Each completed result can be followed back to its request, executor, and applicable authority. Coworkers can inspect recorded work without repeating its effects.

Motherboard’s conversation, coworker identities, requests, invocations, tool results, and replies survive a runtime restart. The reopened conversation retains its authorship and reply links and can continue with the same coworker.

## Constraints

- Store the Motherboard workflow’s records durably. Reopening stored state must preserve identities and must not rerun completed work.
- Apply the [workspace intent](../../INTENT.md) and [Coworker Protocol intent](../cwp/INTENT.md).
- Write shared runtime behavior in RBel, with explanations and executable examples together. Adapters connect that behavior to people, agents, and host services.
- Derive authorship and execution identity from participant-bound sessions. Changing an integration must preserve the coworker's identity and action contract.
- Check applicable authority before dispatching effects. Loading a pack or requesting an action does not itself grant permission to carry it out.
- Keep requests, progress, replies, invocations, and outcomes identifiable and linked. Reading history or recovering a completed request must not rerun its effects.
- Describe implemented enforcement and demonstrated behavior accurately. Keep planned protocol guarantees distinct from the fixture's current capabilities.

## Judgement Guidance

Choose the smallest runtime and adapter changes that complete the Motherboard workflow. Keep shared conversation and execution behavior in RBel and host I/O in adapters. Use repeatable checks for routing and records, and a real AI coworker for acceptance. Choose the simplest storage implementation that preserves the workflow across restarts.

## Escalation Conditions

Raise proposed changes to coworker identity, authority boundaries, action contracts, or the meaning of recorded history with Randall when they would change guarantees that other coworkers rely on. Explain the affected workflow and decision needed. Seek additional authority from whoever can grant it when work exceeds the current scope.

## Verification Steps

- Complete the [Motherboard acceptance case](../../projects/motherboard/INTENT.md) with a real AI coworker, saved Gmail tool results, and a reply visible in the original Motherboard conversation.
- Verify the author, conversation membership, and source-message link of the answer.
- Attempt execution and completion with an unauthorized session or incorrect integration. Verify rejection before effects occur.
- Follow the answer through its invocation and tool records. Repeat reads of completed work and verify that execution does not repeat.
- Stop and restart the runtime after completing the exchange. Reopen the same conversation and verify that its records, identities, and reply links are intact, with no repeated tool calls or replies.
- Send a follow-up after reopening and verify that the coworker can use the stored conversation context.

## Activation / Revalidation

This intent is active. Use this intent when changing CWR's graph operations, pack assembly, sessions, execution, storage, or adapter boundaries. Revisit it when a real workflow exposes missing behavior or a protocol change affects runtime guarantees.

## Appendix

- [Motherboard milestone intent](../../projects/motherboard/INTENT.md)
- [Parent workspace intent](../../INTENT.md)
- [Coworker Protocol intent](../cwp/INTENT.md)
- [Coworker Protocol draft](../cwp/cwp.rbel.md)
- [In-memory runtime](runtime.rbel.md)
- [RBel intent](../rbel/INTENT.md)
- [CWR CLI policy draft](../../memos/policies/cwr-cli.md)
