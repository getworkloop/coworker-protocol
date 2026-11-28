# A document edit under a direct grant

The runtime lets the editor change the room in `team-meeting.md`. When the AI submits the same change for `other-meeting.md`, the runtime denies the request before calling the editor. Both attempts use the same request and grant.

## The request and grant

A person asks an AI coworker to change Room 3 to Room 4 in `team-meeting.md` and return the diff. The person grants the software editor permission to apply a patch to that document for this request. The AI submits the edit. The software editor is the coworker the grant authorizes to write.

| Record | Reference | What it identifies |
| --- | --- | --- |
| Request | `~@/requests/meeting-location` | The change the person asked the AI to make |
| Grant | `~@/grants/meeting-location` | The editor, the `apply-patch` operation, and `cwp://org.example/team-meeting.md` |

References starting with `~@/` identify records within the example graph rooted at `cwp://org.example/`.

## The runtime checks the proposed edit

The runtime records each submitted edit as an invocation. It links both invocations to the original request and records the AI as caller, the editor as designated actor, and `apply-patch` as the operation. It resolves each target and uses the same grant to check whether the editor, operation, and resolved target match. The scope rule makes all three comparisons.

| Invocation | Resolved target | Decision |
| --- | --- | --- |
| `~@/invocations/team-meeting-edit` | `cwp://org.example/team-meeting.md` | All three inputs match the grant. |
| `~@/invocations/other-meeting-edit` | `cwp://org.example/other-meeting.md` | The target falls outside the grant. |

```rbel code
(def edit-in-scope ((grantee granted-operation granted-target)
                    editor operation target)
  (and (= grantee editor)
       (= granted-operation operation)
       (= granted-target target)))
```

```rbel code
(def plan-edit ((grant-ref grantee granted-operation granted-target)
                (editor operation target filename))
  (list 'decision grant-ref
    (and (edit-in-scope (list grantee granted-operation granted-target)
                        editor operation target)
         (list 'dispatch editor operation filename))))
```

The document uses these records to produce the grant and both decisions. Each decision carries the grant reference and either a dispatch instruction or `nil`.

```rbel code
(set grant '(~@/grants/meeting-location editor apply-patch cwp://org.example/team-meeting.md)
     alternate-grant '(~@/grants/meeting-location editor apply-patch cwp://org.example/other-meeting.md)
     team-edit '(editor apply-patch cwp://org.example/team-meeting.md team-meeting.md)
     other-edit '(editor apply-patch cwp://org.example/other-meeting.md other-meeting.md))

grant
(plan-edit grant team-edit)
(plan-edit grant other-edit)
```

```rbel example
(plan-edit grant team-edit)
=> (decision ~@/grants/meeting-location (dispatch editor apply-patch team-meeting.md))
```

```rbel example
(plan-edit grant other-edit)
=> (decision ~@/grants/meeting-location nil)
```

The proposed edits stay the same when the person grants access to the other document.

```rbel example
(plan-edit alternate-grant team-edit)
=> (decision ~@/grants/meeting-location nil)
```

```rbel example
(plan-edit alternate-grant other-edit)
=> (decision ~@/grants/meeting-location (dispatch editor apply-patch other-meeting.md))
```

## What happens to the files

The runtime calls the editor for the first invocation. The editor applies the patch and returns this diff.

```diff
--- a/team-meeting.md
+++ b/team-meeting.md
@@ -1 +1 @@
-Location: Room 3
+Location: Room 4
```

The runtime records the diff at `~@/outcomes/team-meeting-edit`. For the second invocation, it records the target mismatch at `~@/outcomes/other-meeting-edit` before dispatch. The second file still contains `Location: Room 3`.

## Run the walkthrough

From the repository root in the development shell, run the document to print its grant and both decisions. The document uses no file-editing operations.

```sh
rbel projects/cwp-launch/examples/document-edit/trace.rbel.md
rbel check projects/cwp-launch/examples/document-edit/trace.rbel.md
```

To see the actual file changes, run the shell fixture.

```sh
sh projects/cwp-launch/examples/document-edit/walkthrough.sh
```

The shell runner supplies the same grant record it prints to the RBel planner. RBel returns the grant reference and a dispatch instruction or a denial for each invocation. The runner applies the instruction to a temporary file and prints the diff. It checks that the denied file is unchanged.

Run it again with `other-meeting.md` as the grant target. The request and invocations stay the same. The editor now changes `other-meeting.md`, and the runner verifies that `team-meeting.md` is unchanged.

```sh
sh projects/cwp-launch/examples/document-edit/walkthrough.sh other-meeting.md
```

## Scope rule checks

All four examples use the same grant. The first call matches it. Each remaining call changes one input.

```rbel code
(set meeting-edit-grant
     '(editor apply-patch "cwp://org.example/team-meeting.md"))
```

```rbel example
(edit-in-scope meeting-edit-grant
               'editor 'apply-patch "cwp://org.example/team-meeting.md")
=> t
```

```rbel example
(edit-in-scope meeting-edit-grant
               'editor 'apply-patch "cwp://org.example/other-meeting.md")
=> nil
```

```rbel example
(edit-in-scope meeting-edit-grant
               'other-editor 'apply-patch "cwp://org.example/team-meeting.md")
=> nil
```

```rbel example
(edit-in-scope meeting-edit-grant
               'editor 'replace-document "cwp://org.example/team-meeting.md")
=> nil
```
