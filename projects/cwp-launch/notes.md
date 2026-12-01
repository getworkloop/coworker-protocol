# Coworker Protocol walkthrough plan

The first milestone is [Text Adventuring](../../areas/cwp/text-adventuring/pack.rbel.md), an introduction to people, software, and AI working through the same protocol. [Workspace intent](../../INTENT.md)

## Current state

The introductory prose and document structure are in place. The GM™ progression is person, then software, then AI, with the same coworker identity and action contract. The earlier runtime implementation has been cleared. The executable pack, instance assembly, and turns remain to be built. The Pocket Monsters saved-instance file exists as a title-only placeholder; persistence is not implemented.

## Walkthrough structure

- [Pack](../../areas/cwp/text-adventuring/pack.rbel.md): reusable actions, roles, coworkers, adapters, integrations, and pack assembly.
- [Instance](../../areas/cwp/text-adventuring/instance.rbel.md): combine the pack with a runtime to create a session and establish graph ownership and checkpoints.
- [Invocation example](../../areas/cwp/text-adventuring/invocation-example.rbel.md): select the current viewer, send messages, and follow turns with the GM™ backed by a person, software, then AI.
- [Scratchpad](../../areas/cwp/text-adventuring/scratchpad.rbel.md): deferred questions about changing the GM™'s active integration and distinguishing graph ownership from the current viewer.

## First adventure and saved state

Pocket Monsters is the first adventure: Pokémon-like creature collecting and exploration. Its starting prompt establishes the setting and initial situation. Future adventures can supply different starting prompts with the same Text Adventuring coworkers and action contracts.

The host will store the saved graph in [instances/pocket-monsters.rbel.md](../../areas/cwp/text-adventuring/instances/pocket-monsters.rbel.md). This document will contain the instance identity, pack reference, starting prompt, current checkpoint, and graph records. The runtime saves state as play develops. The saved-state representation and retention of earlier checkpoints still need to be defined.

The instance setup creates a new saved game or opens an existing one. Creating assigns a new identity; opening restores the saved identity and records without replaying completed actions. The invocation example operates on that saved instance.

## First milestone: order of work

1. Define the GM™ response and Roller action contracts in the pack. Add the supporting executable CWP definitions as needed, before their first executable use.
2. Complete the roles, coworkers, adapters, integrations, and pack assembly. Keep the GM™ identity and contract independent of its execution implementation.
3. Define the saved-state format and create/open operations. Assemble Pocket Monsters from the pack, runtime, and starting prompt, with "You™" as graph owner. Save its identity, checkpoints, and graph records as RBel in `instances/pocket-monsters.rbel.md`.
4. Run the person-backed GM™ turn: send the player's message, receive it as GM™, and reply in the same conversation.
5. Run the software-backed GM™ turn: invoke Roller, obtain a repeatable result, and use the outcome in the reply. Define the seed and expected result beside the example.
6. Run the AI-backed GM™ turn through the same action contract, using the Codex integration.
7. Save and reopen the instance, verifying that its identity and completed records survive without repeating actions. Inspect completed turns without replaying them. Check authorship, addressees, conversation membership, and reply links. Follow the software GM™'s reply to the roll outcome, the outcome to its invocation, and the invocation to the player's message.

Follow the [RBel style guide](../../areas/rbel/style-guide.rbel.md). Introduce each idea in prose, show its implementation, then demonstrate it with a nearby runnable example. Randall edits the walkthrough prose; the assistant handles code blocks and structure and flags disagreements for Randall.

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

1. Use the written traces to fill the relevant gaps in the CWP draft, starting with Policy Grant, Invocation, and Outcome. [CWP core definitions](../../areas/cwp/cwp.rbel.md#cwp-core-definitions)
2. Run both cases end to end. Use RBel where an executable rule and its examples help pin down the expected behavior.
3. Have a reviewer reconstruct why the edit was allowed, confirm the diff matches the request, and verify why the second attempt was denied.
4. In a second walkthrough, let the AI delegate to the editor. Check that the AI’s grant explicitly permits delegation and that the editor’s grant stays within the original scope.
