# Document edit scope

A person asks an AI coworker to change the meeting location from Room 3 to Room 4 and grants the editor permission to patch `team-meeting.md`. The runtime calls `edit-in-scope` to check whether the proposed editor, operation, and resolved target match that grant.

```rbel code
(def edit-in-scope ((grantee granted-operation granted-target)
                    editor operation target)
  (and (= grantee editor)
       (= granted-operation operation)
       (= granted-target target)))
```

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

The [invocation traces](trace.md) show what the runtime records when the target matches and when it denies the edit before dispatch.

## Plan the invocation

The walkthrough supplies the grant it records and the inputs from the invocation. Bel returns the grant reference and either a dispatch instruction or `nil`. The host applies the patch only when Bel returns a dispatch instruction.

```rbel code
(def plan-edit ((grant-ref grantee granted-operation granted-target)
                (editor operation target filename))
  (list 'decision grant-ref
    (and (edit-in-scope (list grantee granted-operation granted-target)
                        editor operation target)
         (list 'dispatch editor operation filename))))
```
