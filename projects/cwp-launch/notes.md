# Coworker Protocol walkthrough plan

Start with [Text Adventuring](../../areas/cwp/text-adventuring/pack.rbel.md), an introduction to people, software, and AI working through the same protocol. [Workspace intent](../../INTENT.protected.rbel.md)

## Walkthrough structure

- The [executable pack](../../areas/cwp/text-adventuring/pack.rbel.md) introduces the reusable actions, coworkers, roles, adapters, and integrations.
- The [demo runtime](../../areas/cwp/text-adventuring/runtime-demo.rbel.md) checks grants and records requests, replies, and outcomes. The [runtime design notes](../../areas/cwp/text-adventuring/runtime-scratchpad.rbel.md) describe the broader design.
- The [Pocket Monsters setup](../../areas/cwp/text-adventuring/instance-pocket-monster.rbel.md) supplies the scenario, starting state, owner, and initial grants. [Local bindings](../../areas/cwp/text-adventuring/runtime-bindings.rbel.md) supply installed adapters. [Assembly checks](tests/pack-assembly.rbel.md) verify isolation and all-or-nothing validation without provider calls.
- The [scratchpad](../../areas/cwp/text-adventuring/scratchpad.rbel.md) collects authority and session decisions, open questions, and later-turn sketches. The [Dungeon Crawler setup](../../areas/cwp/text-adventuring/instance-dungeon-crawler.rbel.md) and [walkthrough](../../areas/cwp/text-adventuring/invocation-dungeon-crawler.rbel.md) now reuse the pack with separate crypt narration and a software door check. [Two-adventure checks](tests/dungeon-crawler.rbel.md) verify that loading and playing it preserves existing Pocket Monsters sessions and state.

## Walkthrough for delegated authority

The [document-edit walkthrough](document-edit-walkthrough/INTENT.md) demonstrates whether the runtime applies or denies an edit under a direct grant. It builds on [Bel execution](../../archive/bel-execution/INTENT.md) and [RBel document checking](../../archive/rbel-document-checking/INTENT.md).

The [runnable document-edit walkthrough](examples/document-edit/trace.rbel.md) shows both outcomes and checks the grant against the matching edit and a mismatch in each input.

Use a disposable workspace document with a meeting location that needs updating. The person asks the AI coworker to update the location and show the resulting diff. The AI chooses the wording and prepares a patch. A deterministic editing coworker checks whether it has authority to apply that patch to the named document.

### Request and grant

The person asks the AI to change the meeting location in `team-meeting.md` from Room 3 to Room 4 and show the diff. The person authorizes the AI to submit the edit request and directly grants the editor permission to apply a patch to `team-meeting.md` for this request. The grant records the person as grantor, the editor as grantee, the patch operation, and the document it covers.

### Authorized edit

The AI drafts the patch and submits it to the editor. The invocation identifies the AI as caller and links to the original request. The editor checks the grant against the operation and target, applies the patch, and returns the diff showing the change from Room 3 to Room 4. The outcome links to the invocation and records the grant used for the write.

### Denied edit

In a separate test, the AI submits a well-formed patch targeting `other-meeting.md` under the same request and grant. The authority check denies the attempt before any write because the grant names `team-meeting.md`. The trace records the caller, attempted target, and reason for denial. The reviewer compares the second document’s contents before and after the attempt to verify that the write was prevented.

## Stock and custom coworkers

Dungeon Crawler uses the stock @you, @gm, and Roller. Pocket Monsters creates
that same stock graph, then its owner adds @monsterGM using `cwr/extend--graph`.
The pack does not name either adventure or choose coworkers from scenario data.
Extension validates the full configuration before replacing checkpoint zero;
a graph that has started play cannot be extended by this setup operation.
