# Shared software adapter checks

Two coworkers use the same installed software adapter with distinct handlers.
Assembly leaves both handlers uncalled. Each invocation selects the handler
bound to its coworker, integration, and action.

```rbel code=shared-software-setup
(load "../../../areas/cwr/runtime.rbel.md")
(load "../../../areas/cwr/adapters/software.rbel.md")
(load "../../../areas/cwp/roller/pack.rbel.md")
(set software-check/first-calls 0)
(set software-check/second-calls 0)
(def software-check/first (session invocation input)
  (set software-check/first-calls (+ 1 software-check/first-calls))
  (roller/roll-action session invocation input))
(def software-check/second (session invocation input)
  (set software-check/second-calls (+ 1 software-check/second-calls))
  (roller/roll-action session invocation input))
(def software-check/coworker (ref integration handler)
  (cwp/define-coworker
    (list (list 'ref ref)
          (list 'actions (list (list 'roll--die roller/roll-contract)))
          (list 'integrations (list (list integration 'cwr/adapters/software 'action)))
          (list 'default_integration integration)
          (list 'action_bindings (list (list integration 'roll--die handler))))))
(set software-check/pack
  (cwp/define-pack
    (list '(ref shared-software-check)
          (list 'coworkers
            (list (software-check/coworker 'one 'one/software software-check/first)
                  (software-check/coworker 'two 'two/software software-check/second)))
          '(parameters nil) '(resources nil)
          '(capabilities (read-resource roll--die execute--invocation complete--invocation)))))
(set software-check/setup
  '((ref shared-software-check) (runtime_ref software-check-runtime) (owner_ref one)
    (parameters nil)
    (grants ((read one (read-resource)) (roll one (roll--die))
             (first-work one (execute--invocation complete--invocation))
             (second-work two (execute--invocation complete--invocation))))
    (execution_grants (((one one/software) (first-work))
                       ((two two/software) (second-work))))))
(set software-check/adapters
  (list (list 'cwr/adapters/software 'action cwr/adapters/software)))
(set software-check/graph
  (cwr/create-graph software-check/pack software-check/setup software-check/adapters))
(if (no (= '(0 0) (list software-check/first-calls software-check/second-calls)))
    (err 'assembly-called-software))
(set software-check/caller
  (cwr/open-session 'software-check-runtime software-check/graph 'one 'one/software))
(def software-check/roll (actor integration grant seed expected)
  (withs (invocation (cwr/request-invocation software-check/caller actor 'roll--die
                       (list (list 'request_id (prs actor))
                             (list 'required_execution_integration_ref integration)
                             (list 'input (list '(sides 20) (list 'seed seed)))) '(roll))
          executor (cwr/open-session 'software-check-runtime software-check/graph actor integration)
          outcome (cwr/run-invocation executor invocation (list grant))
          data (std/field (cwr/read-resource software-check/caller outcome 'latest '(read)) 'data))
    (if (no (and (= 200 (std/field data 'status_code))
                 (= expected (std/field (std/field data 'result) 'value))))
        (err 'wrong-software-result))
    (if (no (= outcome (cwr/run-invocation executor invocation (list grant))))
        (err 'completed-software-repeated))))
(software-check/roll 'one 'one/software 'first-work 7 8)
(software-check/roll 'two 'two/software 'second-work 11 12)
(if (no (= '(1 1) (list software-check/first-calls software-check/second-calls)))
    (err 'wrong-software-handler-selected))
```

A malformed handler is rejected before graph creation can execute any work.

```rbel code=reject-software-handler
(set software-check/invalid
  (put 'coworkers
    (list (list (put 'action_bindings '(((one/software roll--die invalid)))
                    (car (std/field software-check/pack 'coworkers))))) software-check/pack))
(if (safe (list (cwp/define-pack software-check/invalid)))
    (err 'invalid-software-handler-defined))
(if (safe (list (cwr/create-graph software-check/invalid software-check/setup software-check/adapters)))
    (err 'invalid-software-handler-assembled))
(if (no (= '(1 1) (list software-check/first-calls software-check/second-calls)))
    (err 'rejected-assembly-called-software))
```

## Declared Roller tool calls

This check substitutes a scripted turn for the model. Inside a real
Pocket Monsters response invocation, it delivers the same declared Roller
call twice and checks that CWR returns the original invocation and outcome.

```rbel code=scripted-roller-setup
(load "../../../areas/cwp/text-adventuring/play-pocket-monsters.rbel.md")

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
'shared-software-adapter-checks-passed
```
