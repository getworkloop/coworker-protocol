# Coworker Runtime intent

## Purpose

Make Coworker Protocol usable for real work. Coworker Runtime (CWR) gives people, AI, and software a shared place to receive work, act within their authority, and inspect what happened. It operates the graph of coworkers, conversations, resources, invocations, and outcomes that connects a request to its result.

## Current State

The [in-memory runtime](runtime.rbel.md) supplies participant-bound sessions, versioned resource reads, conversations, and action execution. It separates admitting work, receiving it as the selected executor, and submitting a result. The Text Adventuring examples use it for person-backed and software-backed actions, and the live watchtower demo connects an AI game master.

State lasts for the runtime's lifetime. Grants are fixture operation allowlists; full policy enforcement, persistence, and background scheduling remain deferred. Pack assembly combines included in-memory pack values before creating a graph. The [standalone pack chat project](../../projects/cwr-pack-chat/INTENT.md) targets a two-turn terminal conversation with the Chief of Staff from the TeamWorkspace pack.

## End State

A person can open a CWP pack, connect its coworkers through available adapters, and carry out work through the pack's declared actions. People, AI, and software can perform those actions through the same contracts while preserving coworker identity.

Each completed result can be followed back to its request, executor, and applicable authority. Coworkers can inspect recorded work without repeating its effects. CWR preserves the protocol's meanings as execution methods, interfaces, and storage evolve.

## Constraints

- Apply the [workspace intent](../../INTENT.md) and [Coworker Protocol intent](../cwp/INTENT.md).
- Write shared runtime behavior in RBel, with explanations and executable examples together. Adapters connect that behavior to people, agents, and host services.
- Derive authorship and execution identity from participant-bound sessions. Changing an integration must preserve the coworker's identity and action contract.
- Check applicable authority before dispatching effects. Loading a pack or requesting an action does not itself grant permission to carry it out.
- Keep requests, progress, replies, invocations, and outcomes identifiable and linked. Reading history or recovering a completed request must not rerun its effects.
- Describe implemented enforcement and demonstrated behavior accurately. Keep planned protocol guarantees distinct from the fixture's current capabilities.

## Tradeoffs

Prioritize complete, usable workflows over additional runtime machinery. Start with the smallest implementation that lets coworkers carry out and inspect real work, then extend it when a workflow requires more.

Preserve identity, authority, and the meaning of recorded results when choosing execution or storage techniques. Leave implementation choices open where they preserve those guarantees.

## Judgement Guidance

Use the standalone pack chat and Text Adventuring workflows to decide what CWR needs next. Follow a request through execution and inspection; address gaps that prevent a coworker from completing or understanding the work.

Use deterministic adapters for repeatable checks and real people or agents to establish that a workflow is usable. Keep interfaces focused on the work the coworker needs to do.

## Escalation Conditions

Raise proposed changes to coworker identity, authority boundaries, action contracts, or the meaning of recorded history with Randall when they would change guarantees that other coworkers rely on. Explain the affected workflow and decision needed. Seek additional authority from whoever can grant it when work exceeds the current scope.

## Verification Steps

- Open the actual TeamWorkspace pack and complete two terminal exchanges with the Chief of Staff. Verify that the second response uses the first exchange and that both replies retain the correct author and source-message link.
- Run a declared action through person and software integrations, and exercise the AI-backed game master. Check that each uses the intended coworker identity and contract.
- Attempt execution and completion with an unauthorized session or incorrect integration. Verify rejection before the requested effects occur.
- Follow a completed result to its source request, invocation, selected integration, and authority records. Repeat reads and completed-request recovery and verify that execution does not repeat.
- Check that resource reads at earlier checkpoints return the recorded versions. Verify that the current in-memory runtime loses its state when stopped; require save-and-reopen checks when persistence is introduced.

## Activation / Revalidation

Use this intent when changing CWR's graph operations, pack assembly, sessions, execution, or adapter boundaries. Revisit it when a real workflow exposes missing behavior, a protocol change affects runtime guarantees, or persistence and scheduling become active work.

## Appendix

- [Parent workspace intent](../../INTENT.md)
- [Coworker Protocol intent](../cwp/INTENT.md)
- [Coworker Protocol draft](../cwp/cwp.rbel.md)
- [In-memory runtime](runtime.rbel.md)
- [RBel intent](../rbel/INTENT.md)
- [Text Adventuring intent](../cwp/text-adventuring/INTENT.md)
- [Standalone pack chat intent](../../projects/cwr-pack-chat/INTENT.md)
- [Document-edit walkthrough intent](../../projects/cwp-launch/document-edit-walkthrough/INTENT.md)
- [CWR CLI policy draft](../../memos/policies/cwr-cli.md)
