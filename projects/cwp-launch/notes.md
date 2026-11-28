# Coworker Protocol walkthrough notes

The first milestone is one collaboration among a person, an AI coworker, and a deterministic software coworker. A reviewer should be able to trace the outcome to the original request, the actors involved, and the authority behind each action. [Workspace intent](../../INTENT.md)

## First walkthrough

The work is tracked in [Bel execution](../bel-execution/INTENT.md), [RBel document checking](../rbel-document-checking/INTENT.md), and the [CWP document edit walkthrough](document-edit-walkthrough/INTENT.md).

The [RBel edit scope example](examples/document-edit/edit-scope.rbel.md) checks the grant against the matching edit and a mismatch in each input. The [invocation traces](examples/document-edit/trace.md) show the records for both outcomes.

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
