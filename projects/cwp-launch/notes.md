# Coworker Protocol walkthrough plan

The first milestone is [Text Adventuring](../../areas/cwp/text-adventuring/pack.rbel.md), an introduction to people, software, and AI working through the same protocol. [Workspace intent](../../INTENT.protected.rbel.md)

## Current state

The runnable [Pocket Monsters walkthrough](../../areas/cwp/text-adventuring/invocation-pocket-monster.rbel.md) opens with a person as @gm, then asks the custom @monsterGM coworker for the berry turn. @monsterGM’s reply links to the player’s offer and Roller’s stored result of 8. Both turns run with an in-memory graph.

The [live Pocket Monsters demo](../../areas/cwp/text-adventuring/play-pocket-monsters.rbel.md) opens a fresh watchtower conversation in the RBel REPL. Each player move uses the same Codex thread. Continuing directly from the prepared transcript into live play remains part of the walkthrough plan. In-memory pack inclusion is implemented: Text Adventuring includes Roller. Saved adventures remain planned. RBel’s standard library supplies `record/get`, which the walkthrough uses to read protocol records. [RBel implementation plan](../../areas/rbel/implementation-plan.md)

The [Roller lifecycle](../../areas/cwp/text-adventuring/invocation-roller.rbel.md)
traces one software action through the shared [in-memory runtime](../../areas/cwr/runtime.rbel.md).
Pocket Monsters delegates its dice work through the same dispatcher. The
[failure checks](tests/roller-lifecycle.rbel.md) exercise invalid input, required
integration mismatch, request-ID conflicts, invalid output, executor failure,
and separate graph state. Requests now return pending work independently of execution. The [person-backed lifecycle](../../areas/cwp/text-adventuring/invocation-person.rbel.md) demonstrates executor receipt and corrected result submission; software uses the same completion boundary through an explicit local runner. [Boundary checks](tests/pending-invocations.rbel.md) cover executor identity, integration, completion grants, and duplicate submissions. Grants remain fixture allowlists; no background worker, persistence, or native adapter transport is implemented.

## Walkthrough structure

- The [executable pack](../../areas/cwp/text-adventuring/pack.rbel.md) introduces the reusable actions, coworkers, roles, adapters, and integrations.
- The [demo runtime](../../areas/cwp/text-adventuring/runtime-demo.rbel.md) checks grants and records requests, replies, and outcomes. The [runtime design notes](../../areas/cwp/text-adventuring/runtime-scratchpad.rbel.md) describe the broader design.
- The [Pocket Monsters setup](../../areas/cwp/text-adventuring/instance-pocket-monster.rbel.md) supplies the scenario, starting state, owner, and initial grants. [Local bindings](../../areas/cwp/text-adventuring/runtime-bindings.rbel.md) supply installed adapters. [Assembly checks](tests/pack-assembly.rbel.md) verify isolation and all-or-nothing validation without provider calls.
- The [scratchpad](../../areas/cwp/text-adventuring/scratchpad.rbel.md) collects authority and session decisions, open questions, and later-turn sketches. The [Dungeon Crawler setup](../../areas/cwp/text-adventuring/instance-dungeon-crawler.rbel.md) and [walkthrough](../../areas/cwp/text-adventuring/invocation-dungeon-crawler.rbel.md) now reuse the pack with separate crypt narration and a software door check. [Two-adventure checks](tests/dungeon-crawler.rbel.md) verify that loading and playing it preserves existing Pocket Monsters sessions and state.

## First milestone: order of work

1. Advance [Bel source completion](../bel-source-completion/INTENT.md), starting with the reader, printer, and stream I/O milestone. Use that foundation for [global assignment warnings](../rbel-global-assignment-warnings/INTENT.md) and [library naming](../rbel-library-naming/INTENT.md), coordinated through the [RBel implementation plan](../../areas/rbel/implementation-plan.md).
2. Define the @gm response and Rolly dice action contracts, with the CWP definitions they require. Complete the pack’s coworkers, roles, adapters, integrations, and assembly. Keep execution adapters distinct from communication adapters.
3. Implement the in-memory runtime and each scenario’s graph setup. Establish @you as graph owner, store the scenario as a separate resource, and create a conversation with @you and @gm already participating. Connect the dependency loads before activating the examples.
4. Run the person-backed @gm turn. @you posts an unaddressed “Let’s play.” @gm reads its inbox and source message, starts a voluntary response with optional atomic acknowledgement, reads scenario and game state, and submits a reply-only proposal. Commit its reply and final outcome together.
5. Run the software-backed @gm turn with a required software execution integration. Define a repeatable dice roll and verify that its result determines the prepared reply.
6. Run the AI-backed @gm turn through the same action contract. Give it the scenario and conversation so far, then leave readers able to continue the adventure.
7. Inspect completed messages, invocations, and outcomes without replaying work. Verify authorship, addressees, conversation membership, reply links, selected integrations, and authority. Verify that stopping the runtime discards graph state.

The @gm defaults to the person execution integration. Software and AI demonstration turns require their integration per invocation, preserving the coworker’s identity and action contract. Other caller selections are preferences unless explicitly required.

Follow the [RBel style guide](../../areas/rbel/style-guide.rbel.md). Randall edits the walkthrough prose; the assistant handles code blocks and structure and flags disagreements for Randall.

## Later persistence milestone

Define saved-state format and persistent create/open operations after the in-memory adventure works. In-memory commits and checkpoints are part of the first runtime; persisting them is deferred. The [Pocket Monsters saved-graph file](../../areas/cwp/text-adventuring/instances/pocket-monsters.rbel.md) is a placeholder. Reopening must retain identity and completed records without repeating actions.

## Later walkthrough for delegated authority

The [document-edit walkthrough](document-edit-walkthrough/INTENT.md) demonstrates whether the runtime applies or denies an edit under a direct grant. It builds on [Bel execution](../../archive/bel-execution/INTENT.md) and [RBel document checking](../../archive/rbel-document-checking/INTENT.md).

The [runnable document-edit walkthrough](examples/document-edit/trace.rbel.md) shows both outcomes and checks the grant against the matching edit and a mismatch in each input.

Use a disposable workspace document with a meeting location that needs updating. The person asks the AI coworker to update the location and show the resulting diff. The AI chooses the wording and prepares a patch. A deterministic editing coworker checks whether it has authority to apply that patch to the named document.

### Request and grant

The person asks the AI to change the meeting location in `team-meeting.md` from Room 3 to Room 4 and show the diff. The person authorizes the AI to submit the edit request and directly grants the editor permission to apply a patch to `team-meeting.md` for this request. The grant records the person as grantor, the editor as grantee, the patch operation, and the document it covers.

### Authorized edit

The AI drafts the patch and submits it to the editor. The invocation identifies the AI as caller and links to the original request. The editor checks the grant against the operation and target, applies the patch, and returns the diff showing the change from Room 3 to Room 4. The outcome links to the invocation and records the grant used for the write.

### Denied edit

In a separate test, the AI submits a well-formed patch targeting `other-meeting.md` under the same request and grant. The authority check denies the attempt before any write because the grant names `team-meeting.md`. The trace records the caller, attempted target, and reason for denial. The reviewer compares the second document’s contents before and after the attempt to verify that the write was prevented.

## Document-edit questions

- How does the grant identify the target document so the editor and reviewer agree on which resource it covers?
- Where does a denial appear in the trace if the authority check stops the edit before the editor runs?

## Document-edit order of work

1. Use the written traces to fill the relevant gaps in the CWP draft, starting with Policy Grant, Invocation, and Outcome. [Supporting CWP definitions](../../areas/cwp/proposals.rbel.md#supporting-definitions-and-executable-packs)
2. Run both cases end to end. Use RBel where an executable rule and its examples help pin down the expected behavior.
3. Have a reviewer reconstruct why the edit was allowed, confirm the diff matches the request, and verify why the second attempt was denied.
4. In a second walkthrough, let the AI delegate to the editor. Check that the AI’s grant explicitly permits delegation and that the editor’s grant stays within the original scope.

## Stock and custom coworkers

Dungeon Crawler uses the stock @you, @gm, and Roller. Pocket Monsters creates
that same stock graph, then its owner adds @monsterGM using `cwr/extend--graph`.
The pack does not name either adventure or choose coworkers from scenario data.
Extension validates the full configuration before replacing checkpoint zero;
a graph that has started play cannot be extended by this setup operation.
