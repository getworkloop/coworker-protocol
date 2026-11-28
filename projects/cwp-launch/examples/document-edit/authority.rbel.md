# Authority for a document edit

A person asks an AI coworker to update the meeting location and grants the deterministic editor permission to apply a patch to one document. The AI submits the patch. The grant names the editor as the actor performing the write.

This rule checks the editor, operation, and target against an applicable grant. The runtime supplies resolved resource identities, checks the result before dispatching the write, and records a denial as the outcome of the attempted invocation.

```rbel code
(def edit-in-scope ((grantee granted-operation granted-target)
                    editor operation target)
  (and (= grantee editor)
       (= granted-operation operation)
       (= granted-target target)))
```

Both examples evaluate the same grant for the same editor and operation. The addresses represent resolved identities in the example graph.

```rbel code
(set meeting-edit-grant
     '(editor apply-patch "cwp://org.example/team-meeting.md"))
```

```rbel example
(edit-in-scope meeting-edit-grant
               'editor 'apply-patch "cwp://org.example/team-meeting.md")
=> t
```

The second document falls outside the grant. The runtime would record the target mismatch and deny the write.

```rbel example
(edit-in-scope meeting-edit-grant
               'editor 'apply-patch "cwp://org.example/other-meeting.md")
=> nil
```
