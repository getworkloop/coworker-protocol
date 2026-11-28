# Document edit invocation traces

A person asks an AI coworker to update the meeting location and grants a deterministic editor permission to apply a patch to one document. The AI submits the patch. The runtime resolves the target and checks the grant before dispatching the editor.

These illustrative CWP records show two independent attempts under the same request and direct grant. Both start with Room 3 in their target document. The caller, editor, operation, and requested content change are the same. The target is the only action input that changes. [RBel scope check](edit-scope.rbel.md)

## Shared request and policy grant

| Record | Reference | Contents |
| --- | --- | --- |
| Request | `~@/requests/meeting-location` | The person asks the AI to change Room 3 to Room 4 in `team-meeting.md` and return the diff. |
| Policy Grant | `~@/grants/meeting-location` | The person grants the editor `apply-patch` on `cwp://org.example/team-meeting.md` for this request. |

All graph-relative references use the example graph rooted at `cwp://org.example/`.

## Invocations

Both invocations link to `~@/requests/meeting-location`. The AI is the caller, the editor is the intended writer, and the operation is `apply-patch`. The runtime evaluates `~@/grants/meeting-location` in both cases.

| Invocation | Resolved target | Scope check |
| --- | --- | --- |
| `~@/invocations/team-meeting-edit` | `cwp://org.example/team-meeting.md` | The editor, operation, and target match. |
| `~@/invocations/other-meeting-edit` | `cwp://org.example/other-meeting.md` | The editor and operation match. The target is outside the grant. |

## Outcomes

| Outcome | Invocation | Recorded result |
| --- | --- | --- |
| `~@/outcomes/team-meeting-edit` | `~@/invocations/team-meeting-edit` | Applied. The editor wrote the change under `~@/grants/meeting-location` and returned the diff below. |
| `~@/outcomes/other-meeting-edit` | `~@/invocations/other-meeting-edit` | Denied before dispatch. The runtime records that the attempted target falls outside `~@/grants/meeting-location`. A before-and-after comparison would show Room 3 in both versions of the second document. |

```diff
--- a/team-meeting.md
+++ b/team-meeting.md
@@ -1 +1 @@
-Location: Room 3
+Location: Room 4
```
