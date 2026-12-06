# Scripted Roller tool call

This walkthrough substitutes a scripted turn for the model. Inside a real
Pocket Monsters response invocation, it delivers the same declared Roller
call twice and checks that CWR returns the original invocation and outcome.

```rbel code=scripted-roller-setup
(load "play-pocket-monsters.rbel.md")

(set scripted-roller/parent nil)

(def scripted-roller/call (session parent executor name call-id input)
  (let invocation (cwr/request-tool session parent name call-id input '(gm-roll-grant))
    (cwr/run-invocation executor invocation '(roller-execute-grant))
    (list invocation (cwr/await-outcome session invocation))))
```

First, try an undeclared tool name and verify that CWR rejects it before
admission. Then compare the two deliveries and verify that the second leaves
the runtime checkpoint unchanged.

```rbel code=scripted-roller-turn
(def text-adventuring/codex-tool-turn (session parent source conversation)
  (set scripted-roller/parent parent)
  (withs (tool (cwr/resolve-tool session)
          name (append "cwp." (std/field tool 'name))
          executor (cwr/open-session pocket-monster/runtime pocket-monster/graph
                     (std/field tool 'target) (std/field tool 'integration))
          before (car (cwr/demo-state pocket-monster/graph)))
    (if (or (safe (cwr/request-tool session parent "cwp.undeclared--roll--die"
                    "unknown" '((sides 6)) '(gm-roll-grant)))
            (no (= before (car (cwr/demo-state pocket-monster/graph)))))
        (err 'undeclared-tool-admitted))
    (withs (first (scripted-roller/call session parent executor name "1" '((sides 6)))
            checkpoint (car (cwr/demo-state pocket-monster/graph))
            repeated (scripted-roller/call session parent executor name "1" '((sides 6)))
            invocation (std/field (cwr/read-resource session (car first) 'latest '(gm-read-grant)) 'data)
            outcome (std/field (cwr/read-resource session (cadr first) 'latest '(gm-read-grant)) 'data))
      (if (and (= first repeated)
               (= checkpoint (car (cwr/demo-state pocket-monster/graph)))
               (id 'gm (std/field invocation 'caller_ref))
               (= parent (std/field invocation 'parent_invocation_ref))
               (= 200 (std/field outcome 'status_code))
               (<= 1 (std/field (std/field outcome 'result) 'value) 6))
          "Verified one @gm Roller invocation and one recorded unseeded result"
          (err 'unexpected-scripted-tool-outcome)))))
```

Drive the scripted turn through the same response entry point as the live
walkthrough.

```rbel code=check-scripted-roller
(if (= (pocket-monster/move "Roll a d6.")
       "Verified one @gm Roller invocation and one recorded unseeded result")
    "Verified duplicate tool delivery"
    (err 'scripted-roll-reply-mismatch))
```

After the response completes, the same session cannot use it to start another
roll.

```rbel code=reject-closed-tool-parent
(let session (cwr/open-session pocket-monster/runtime pocket-monster/graph
                'gm 'gm-codex-integration)
  (let before (car (cwr/demo-state pocket-monster/graph))
    (if (or (safe (cwr/request-tool session scripted-roller/parent "cwp.roller--roll--die"
                    "late" '((sides 6)) '(gm-roll-grant)))
            (no (= before (car (cwr/demo-state pocket-monster/graph)))))
        (err 'closed-tool-parent-admitted)
        "Verified completed responses cannot start tool calls")))
```
