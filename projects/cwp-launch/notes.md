# Coworker Protocol walkthrough notes

The first milestone is [Stuck Door](../../areas/cwp/stuck-door/MAIN.rbel.md), a Dungeons & Dragons–style adventure that demonstrates one turn across a player, a game master, and a software dice roller. [Workspace intent](../../INTENT.md)

## First milestone

Run the turn with the scripted game master and a fixed roll of 4. The game master’s reply should link to the player’s original message and to the recorded roll outcome. A reviewer can follow the outcome to the Roller invocation and back to the player’s message. Once that proof is in place, exercise the same action contract with the Codex-powered game master. [Proof notes](../../areas/cwp/stuck-door/sketch-notes.rbel.md) · [Runtime examples](../../areas/cwp/stuck-door/scratchpad.rbel.md)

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

## Questions to settle first

- How does the grant identify the target document so the editor and reviewer agree on which resource it covers?
- Where does a denial appear in the trace if the authority check stops the edit before the editor runs?

## Order of work

1. Use the written traces to fill the relevant gaps in the CWP draft, starting with Policy Grant, Invocation, and Outcome. [CWP core definitions](../../areas/cwp/cwp.rbel.md#cwp-core-definitions)
2. Run both cases end to end. Use RBel where an executable rule and its examples help pin down the expected behavior.
3. Have a reviewer reconstruct why the edit was allowed, confirm the diff matches the request, and verify why the second attempt was denied.
4. In a second walkthrough, let the AI delegate to the editor. Check that the AI’s grant explicitly permits delegation and that the editor’s grant stays within the original scope.
