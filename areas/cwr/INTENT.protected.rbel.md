# Coworker Runtime intent

## Purpose

Make Coworker Protocol usable for real work. Coworker Runtime (CWR) gives people, AI, and software a shared place to receive work, act within their authority, and inspect what happened. It operates the graph of coworkers, conversations, resources, invocations, and outcomes that connects a request to its result.

## Desired outcome

People, AI, and software can collaborate through CWR, receiving and performing work within their authority. A graph describes coworkers, their integrations, conversations, and other resources; CWR operates the graph and makes the resulting work available to inspect.

Each completed result can be followed back to its request, executor, and applicable authority. Coworkers can inspect recorded work without repeating its effects.

Conversations, coworker identities, requests, invocations, tool results, and replies can survive a runtime restart. Reopened conversations retain their authorship and reply links and can continue with the same coworkers.

The first acceptance case is Hello Assistant: a person defines an in-memory graph and exchanges multiple messages with a real Codex-backed assistant. CWR records who said what and links replies to the requests they fulfill. Tool use and restart recovery follow as later work.

Motherboard is a later acceptance case for tools and recovery: a real AI coworker answers the ParentSquare question by requesting Gmail search and read operations against saved results, then replies in the original conversation. The conversation and its work records survive a restart without repeating completed effects.

## Context

The [in-memory runtime](runtime.rbel.md) supplies participant-bound sessions, versioned resource reads, conversations, and action execution. It separates admitting work, receiving it as the selected executor, and submitting a result. Pack assembly combines included in-memory pack values before creating a graph.

Graphs are in memory by default. The optional [graph log](adapters/graph-log.rbel.md) restores records and retry receipts across processes for a fixed pack and setup. The [TeamWorkloop recovery example](../../projects/teamworkloop/recovery.rbel.md) exercises a conversation with a local model substitute. Grants are fixture operation allowlists. Use the [Motherboard workflow](../../projects/motherboard/INTENT.md) to verify the full path through RBel CWR.

## Constraints

- Store the Motherboard workflow’s records durably. Reopening stored state must preserve identities and must not rerun completed work.
- Apply the [workspace intent](../../INTENT.protected.rbel.md) and [Coworker Protocol intent](../cwp/INTENT.protected.rbel.md).
- Write shared runtime behavior in RBel, with explanations and executable examples together. Adapters connect that behavior to people, agents, and host services.
- Derive authorship and execution identity from participant-bound sessions. Changing an integration must preserve the coworker's identity and action contract.
- Check applicable authority before dispatching effects. Loading a pack or requesting an action does not itself grant permission to carry it out.
- Keep requests, progress, replies, invocations, and outcomes identifiable and linked. Reading history or recovering a completed request must not rerun its effects.
- Describe implemented enforcement and demonstrated behavior accurately. Keep planned protocol guarantees distinct from the fixture's current capabilities.

## Values

Choose the smallest runtime and adapter changes that make each acceptance case work, starting with Hello Assistant. Keep shared conversation and execution behavior in RBel and host I/O in adapters. Use repeatable checks for routing and records, and a real AI coworker for acceptance. Choose the simplest storage implementation that preserves work across restarts when persistence is introduced.

### Assistant graph direction

The Hello Assistant example should make the essential graph visible: the person,
the assistant and its Codex integration, and their conversation. Reusable,
inspectable defaults can supply routine grants and adapter wiring. CWR manages
the integration lifecycle, including starting it on use, reusing it, recovering
from failure, and cleaning up when its host or graph closes.

The graph owns conversation history. The Codex integration may reuse a Codex
conversation as a cache, with separate context for each coworker and CWR
conversation. Favor a fast normal path: trust the maintained mapping rather
than rechecking the full history on every turn. If the cache is unavailable or
known to have diverged, rebuild the context from graph history. The mapping
follows the graph's lifecycle, including persistence when the graph becomes
persistent; the external Codex conversation can still be unavailable and need
reconstruction.

This is intended direction, not a description of all current behavior. In
particular, the in-memory Hello Assistant currently starts a fresh Codex thread
for each response. The representation and recovery of tool activity and other
context beyond conversation messages remain to be worked out.

## Risk Tolerance

Use disposable graphs to test interrupted work, retries and recovery. An experiment can discard its own state. Reopening a shared graph must preserve authorship and avoid repeating completed effects.

## Escalation Conditions

Raise proposed changes to coworker identity, authority boundaries, action contracts, or the meaning of recorded history with Randall when they would change guarantees that other coworkers rely on. Explain the affected workflow and decision needed. Seek additional authority from whoever can grant it when work exceeds the current scope.

## Measures

- In Hello Assistant, define the person, assistant, Codex integration, and conversation; use inspectable defaults for routine setup. Exchange multiple messages with a real assistant and verify message authorship and the links from replies to their requests. This first case is in memory.
- Complete the [Motherboard acceptance case](../../projects/motherboard/INTENT.md) with a real AI coworker, saved Gmail tool results, and a reply visible in the original Motherboard conversation.
- Verify the author, conversation membership, and source-message link of the answer.
- Attempt execution and completion with an unauthorized session or incorrect integration. Verify rejection before effects occur.
- Follow the answer through its invocation and tool records. Repeat reads of completed work and verify that execution does not repeat.
- Stop and restart the runtime after completing the exchange. Reopen the same conversation and verify that its records, identities, and reply links are intact, with no repeated tool calls or replies.
- Send a follow-up after reopening and verify that the coworker can use the stored conversation context.

## Activation

Use this intent when changing CWR's graph operations, pack assembly, sessions, execution, storage, or adapter boundaries.

## Revalidation

Revisit this intent when a real workflow exposes missing behavior or a protocol change affects runtime guarantees.

## Deactivation

This intent applies until it is replaced or retired.

## Appendix

- [Motherboard milestone intent](../../projects/motherboard/INTENT.md)
- [Parent workspace intent](../../INTENT.protected.rbel.md)
- [Coworker Protocol intent](../cwp/INTENT.protected.rbel.md)
- [Coworker Protocol draft](../cwp/cwp.rbel.md)
- [In-memory runtime](runtime.rbel.md)
- [RBel intent](../rbel/INTENT.protected.rbel.md)
- [CWR CLI policy draft](../../memos/policies/cwr-cli.md)
