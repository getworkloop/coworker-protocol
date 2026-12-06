# Scripted Roller tool call

A scripted model adapter sends the Pocket Monsters game master’s Roller tool
call twice. Both deliveries recover the same invocation and outcome. The
fixture uses the adventure's existing grants and Roller software binding.

```rbel code=scripted-roller-tool
(load "instance-pocket-monster.rbel.md")

(set scripted-roller/gm
  (cwr/open-session pocket-monster/runtime pocket-monster/graph
    'gm 'gm-codex-integration))
(set scripted-roller/executor
  (cwr/open-session pocket-monster/runtime pocket-monster/graph
    'roller/coworker 'roller/coworker/integration/software))

(def scripted-roller/call (name call-id input)
  (if (no (= name "cwp.roller--roll--die")) (err 'unknown-tool)
      (let invocation
           (cwr/request-invocation scripted-roller/gm 'roller/coworker 'roll--die
             (list (list 'request_id call-id) (list 'input input)
                   '(required_execution_integration_ref roller/coworker/integration/software))
             '(gm-roll-grant))
        (cwr/run-invocation scripted-roller/executor invocation '(roller-execute-grant))
        (list invocation (cwr/await-outcome scripted-roller/gm invocation)))))

(set scripted-roller/first
  (scripted-roller/call "cwp.roller--roll--die" "1" '((sides 6) (seed 3))))
(set scripted-roller/completed-checkpoint
  (car (cwr/demo-state pocket-monster/graph)))
(set scripted-roller/repeated
  (scripted-roller/call "cwp.roller--roll--die" "1" '((sides 6) (seed 3))))
(set scripted-roller/invocation
  (std/field (cwr/read-resource scripted-roller/gm (car scripted-roller/first)
                'latest '(gm-read-grant)) 'data))
(set scripted-roller/outcome
  (std/field (cwr/read-resource scripted-roller/gm (cadr scripted-roller/first)
                'latest '(gm-read-grant)) 'data))
(if (and (= scripted-roller/first scripted-roller/repeated)
         (= scripted-roller/completed-checkpoint (car (cwr/demo-state pocket-monster/graph)))
         (id 'gm (std/field scripted-roller/invocation 'caller_ref))
         (= 200 (std/field scripted-roller/outcome 'status_code))
         (= 4 (std/field (std/field scripted-roller/outcome 'result) 'value)))
    "Verified one @gm Roller invocation and a recorded result of 4"
    (err 'unexpected-scripted-tool-outcome))
```
