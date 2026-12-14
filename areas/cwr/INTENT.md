# Coworker Runtime intent

## Purpose

Make Coworker Protocol usable for real work. Coworker Runtime (CWR) gives people, AI, and software a shared place to receive work, act within their authority, and inspect what happened. It operates the graph of coworkers, conversations, resources, invocations, and outcomes that connects a request to its result.

## Desired outcome

People, AI, and software can collaborate through CWR, receiving and performing work within their authority. A graph describes coworkers, their integrations, conversations, and other resources; CWR operates the graph and makes the resulting work available to inspect.

Each completed result can be followed back to its request, executor, and applicable authority. Coworkers can inspect recorded work without repeating its effects.

Conversations, coworker identities, requests, invocations, tool results, and replies can survive a runtime restart. Reopened conversations retain their authorship and reply links and can continue with the same coworkers.

The first acceptance case is Hello Assistant: a person defines an in-memory graph and exchanges multiple messages with a real Codex-backed assistant. CWR records who said what and links replies to the requests they fulfill. Next, let the person continue that conversation after closing the terminal. Tool use follows in Motherboard.

Motherboard is a later acceptance case for tools and recovery: a real AI coworker answers the ParentSquare question by requesting Gmail search and read operations against saved results, then replies in the original conversation. The conversation and its work records survive a restart without repeating completed effects.

## Context

The [in-memory runtime](runtime.rbel.md) supplies participant-bound sessions, versioned resource reads, conversations, and action execution. It separates admitting work, receiving it as the selected executor, and submitting a result. Pack assembly combines included in-memory pack values before creating a graph.

The current runtime keeps state only for its lifetime. Durable storage and reopening the Motherboard conversation remain to be implemented and verified. Grants are fixture operation allowlists. The complete [Motherboard workflow](../../projects/motherboard/INTENT.md) needs verification through RBel CWR.

## Constraints

- Store the Motherboard workflow’s records durably. Reopening stored state must preserve identities and must not rerun completed work.
- Apply the [workspace intent](../../INTENT.md) and [Coworker Protocol intent](../cwp/INTENT.md).
- Write shared runtime behavior in RBel, with explanations and executable examples together. Adapters connect that behavior to people, agents, and host services.
- Derive authorship and execution identity from participant-bound sessions. Changing an integration must preserve the coworker's identity and action contract.
- Check applicable authority before dispatching effects. Loading a pack or requesting an action does not itself grant permission to carry it out.
- Keep requests, progress, replies, invocations, and outcomes identifiable and linked. Reading history or recovering a completed request must not rerun its effects.
- Describe implemented enforcement and demonstrated behavior accurately. Keep planned protocol guarantees distinct from the fixture's current capabilities.

### Decisions to raise

Raise proposed changes to coworker identity, authority boundaries, action contracts, or the meaning of recorded history with Randall when they would change guarantees that other coworkers rely on. Explain the affected workflow and decision needed. Seek additional authority from whoever can grant it when work exceeds the current scope.

## Judgment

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

### Continue Hello Assistant after restart

The [local CLI](../../coworkers/cwr/README.md) currently creates a fresh
graph for each command. The next milestone is to reopen the single
[Hello Assistant](scenarios/hello-assistant.rbel.md) conversation automatically
when the same person returns to the same graph.

The local CWR host binds a checkout to a graph. Two checkouts share history
when they connect to the same graph. Copying the project declarations alone
does not give a checkout access to that history. The graph owns the conversation.
In a shared graph, membership and permissions determine what each person can see.

Keep Hello Assistant focused on one person, one real assistant and one
conversation. In v1, multiple clients on the same trusted host can use
the graph concurrently as different declared coworkers. Each client selects
a coworker when opening its session. CWR derives authorship from that session
and checks the selected coworker's membership and grants on each operation.

Local identity selection assumes a trusted operator. It does not authenticate
the person at the terminal. Defer authentication, enrolling new people and
choosing among threads.

CWR supplies the visible exchange with authors and reply links. A fresh
assistant session must be able to continue from those messages alone.
Opening the conversation must not repeat completed work.

### Local graph storage

Build CWR on **CWP-DB**, the working name for reusable graph storage in
this repository. Adapt the essential SQLite primitives from
`wlp-mono/packages/cwpdb` and expose them to RBel. Other applications
should be able to store and traverse nodes and ordered relationships
using canonical CWP references without running CWR. CWR checks permissions
and decides how messages, replies, invocations and outcomes relate.

CWP-DB v1 persists the current graph. Keep messages, authorship, reply
links, outcomes and retry receipts across restarts. Mutable records retain
their latest committed state. Defer reopening earlier graph checkpoints.
Measure storage growth and read time as the conversation grows.

The local CWR host manages one SQLite database per graph. Keep the database
and the checkout binding outside the source tree. Use the [XDG user data
directory](https://specifications.freedesktop.org/basedir/latest/) for the
original records. The proposed graph directory is
`$XDG_DATA_HOME/coworker-protocol/cwr/graphs/<graph-id>/`, with
`~/.local/share` as the default data root. Clearing caches or deleting a
checkout must leave the graph intact.

On the first message from an unbound checkout, create a graph and remember
the binding. Reading help leaves storage untouched. A person can explicitly
connect another checkout to an existing graph. If a bound graph is missing
or unreadable, report the problem so the person can recover their history.

## Measures

- In Hello Assistant, define the person, assistant, Codex integration, and conversation; use inspectable defaults for routine setup. Exchange multiple messages with a real assistant and verify message authorship and the links from replies to their requests. This first case is in memory.
- Give Hello Assistant a unique phrase and wait for its reply. Close the CLI and the provider session. Reopen the same graph in a new process and verify that both messages appear once with their original authors and reply link. Ask for the phrase without repeating it. Verify the real assistant answers correctly in the same conversation and links its new reply to the follow-up.
- Open two local clients as different declared coworkers in the same conversation. Post concurrently and reopen the graph. Verify both messages appear exactly once with the correct authors and consistent ordering. Retry a completed request and verify its work does not run again.
- Give only one coworker access to a resource. Verify that only that session can read it while both clients are connected. Reject an undeclared coworker at session creation.
- Open the same project declarations against a different graph and verify that the original conversation is absent.
- Clear the cache and reopen the original graph from a second checkout explicitly bound to it. Verify the original exchange is still available and no completed work runs again.
- Complete the [Motherboard acceptance case](../../projects/motherboard/INTENT.md) with a real AI coworker, saved Gmail tool results, and a reply visible in the original Motherboard conversation.
- Verify the author, conversation membership, and source-message link of the answer.
- Attempt execution and completion with an unauthorized session or incorrect integration. Verify rejection before effects occur.
- Follow the answer through its invocation and tool records. Repeat reads of completed work and verify that execution does not repeat.
- Stop and restart the runtime after completing the exchange. Reopen the same conversation and verify that its records, identities, and reply links are intact, with no repeated tool calls or replies.
- Send a follow-up after reopening and verify that the coworker can use the stored conversation context.

## Activation

This intent is active. Use this intent when changing CWR's graph operations, pack assembly, sessions, execution, storage, or adapter boundaries.

## Revalidation

Revisit this intent when a real workflow exposes missing behavior or a protocol change affects runtime guarantees.

## Appendix

- [Motherboard milestone intent](../../projects/motherboard/INTENT.md)
- [Parent workspace intent](../../INTENT.md)
- [Coworker Protocol intent](../cwp/INTENT.md)
- [Coworker Protocol draft](../cwp/cwp.rbel.md)
- [In-memory runtime](runtime.rbel.md)
- [RBel intent](../rbel/INTENT.md)
- [CWR CLI policy draft](../../memos/policies/cwr-cli.md)
