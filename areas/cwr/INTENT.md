# Coworker Runtime intent

## Purpose

Make Coworker Protocol usable for real work. Coworker Runtime (CWR) gives people, AI, and software a shared place to receive work, act within their authority, and inspect what happened. It operates the graph of coworkers, conversations, resources, invocations, and outcomes that connects a request to its result.

## Current State

The [in-memory runtime](runtime.rbel.md) supplies participant-bound sessions, versioned resource reads, conversations, and action execution. It separates admitting work, receiving it as the selected executor, and submitting a result. Pack assembly combines included in-memory pack values before creating a graph.

State lasts for the runtime’s lifetime. Grants are fixture operation allowlists. The complete [Motherboard workflow](../../projects/motherboard/INTENT.md) needs verification through RBel CWR.

## End State

One real AI coworker runs through RBel CWR and answers the ParentSquare question in Motherboard. It requests Gmail search and read operations against saved results and returns an answer in the same conversation linked to the incoming message.

Each completed result can be followed back to its request, executor, and applicable authority. Coworkers can inspect recorded work without repeating its effects.

## Constraints

- Apply the [workspace intent](../../INTENT.md) and [Coworker Protocol intent](../cwp/INTENT.md).
- Write shared runtime behavior in RBel, with explanations and executable examples together. Adapters connect that behavior to people, agents, and host services.
- Derive authorship and execution identity from participant-bound sessions. Changing an integration must preserve the coworker's identity and action contract.
- Check applicable authority before dispatching effects. Loading a pack or requesting an action does not itself grant permission to carry it out.
- Keep requests, progress, replies, invocations, and outcomes identifiable and linked. Reading history or recovering a completed request must not rerun its effects.
- Describe implemented enforcement and demonstrated behavior accurately. Keep planned protocol guarantees distinct from the fixture's current capabilities.

## Judgement Guidance

Choose the smallest runtime and adapter changes that complete the Motherboard workflow. Keep shared conversation and execution behavior in RBel and host I/O in adapters. Use repeatable checks for routing and records, and a real AI coworker for acceptance.

## Escalation Conditions

Raise proposed changes to coworker identity, authority boundaries, action contracts, or the meaning of recorded history with Randall when they would change guarantees that other coworkers rely on. Explain the affected workflow and decision needed. Seek additional authority from whoever can grant it when work exceeds the current scope.

## Verification Steps

- Complete the [Motherboard acceptance case](../../projects/motherboard/INTENT.md) with a real AI coworker, saved Gmail tool results, and a reply visible in the original Motherboard conversation.
- Verify the author, conversation membership, and source-message link of the answer.
- Attempt execution and completion with an unauthorized session or incorrect integration. Verify rejection before effects occur.
- Follow the answer through its invocation and tool records. Repeat reads of completed work and verify that execution does not repeat.

## Activation / Revalidation

This intent is active. Use this intent when changing CWR's graph operations, pack assembly, sessions, execution, or adapter boundaries. Revisit it when a real workflow exposes missing behavior, a protocol change affects runtime guarantees, or persistence and scheduling become active work.

## Appendix

- [Motherboard milestone intent](../../projects/motherboard/INTENT.md)
- [Parent workspace intent](../../INTENT.md)
- [Coworker Protocol intent](../cwp/INTENT.md)
- [Coworker Protocol draft](../cwp/cwp.rbel.md)
- [In-memory runtime](runtime.rbel.md)
- [RBel intent](../rbel/INTENT.md)
- [CWR CLI policy draft](../../memos/policies/cwr-cli.md)
