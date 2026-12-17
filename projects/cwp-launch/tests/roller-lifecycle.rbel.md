# Software-action failure and isolation checks

Load the runnable lifecycle, then vary inputs, routing, and executor behavior.
These checks use disposable in-memory state and no provider.

```rbel code=action-check-setup
(require "~@/areas/cwp/text-adventuring/invocation-roller.rbel.md")

(define-function roller-check/status (request grants)
  (let invocation (cwr/request--invocation roller-example/session 'roller/coworker 'roll--die request grants)
    (if (identical? 'pending (record/get (roller-example/read invocation) 'state))
        (cwr/run--invocation roller-example/executor-session invocation '(roller-execute)))
    (record/get (roller-example/read (cwr/await--outcome roller-example/session invocation)) 'status_code)))

(if (not (= 400 (roller-check/status
  '((request_id "bad-input") (input ((sides 0) (seed 7)))) '(you-roll))))
    (error 'invalid-input-dispatched))
(if (not (= 422 (roller-check/status
  '((request_id "bad-route") (required_execution_integration_ref missing)
    (input ((sides 20) (seed 7)))) '(you-roll))))
    (error 'required-route-ignored))
(if (not (= 1 roller-example/executions)) (error 'rejected-request-dispatched))

(set roller-check/checkpoint (first (cwr/get--graph-state roller-example/graph)))
(if (safe (list (cwr/request--invocation roller-example/session 'roller/coworker 'roll--die
  '((request_id "roll-1") (input ((sides 6) (seed 7)))) '(you-roll))))
    (error 'changed-request-id-accepted))
(if (not (= roller-check/checkpoint (first (cwr/get--graph-state roller-example/graph))))
    (error 'conflict-changed-graph))
```

An invalid executor result and a failed executor both produce retained failure
outcomes. They must never be recorded as successful dice actions.

```rbel code=action-check-executors
(set roller-check/fixture
  (bel/xar roller-example/graph
  (put 'action_handlers
    (list (list (list '(roller/coworker roller/coworker/integration/software roll--die)
      (function (session invocation input) '((value 0))))))
    (first roller-example/graph))))
(if (not (= 500 (roller-check/status
  '((request_id "invalid-output") (input ((sides 20) (seed 7)))) '(you-roll))))
    (error 'invalid-output-accepted))
(set roller-check/fixture
  (bel/xar roller-example/graph
  (put 'action_handlers
    (list (list (list '(roller/coworker roller/coworker/integration/software roll--die)
      (function (session invocation input) (error 'executor-crashed)))))
    (first roller-example/graph))))
(if (not (= 500 (roller-check/status
  '((request_id "failed-executor") (input ((sides 20) (seed 7)))) '(you-roll))))
    (error 'executor-failure-unrecorded))

(set roller-check/other (cwr/create--graph roller-example/pack (record/get roller-example/setup 'owner_ref) roller-example/setup roller-example/adapters))
(if (not (= 0 (first (cwr/get--graph-state roller-check/other)))) (error 'graph-state-shared))
(if (any? (second (cwr/get--graph-state roller-check/other))
          (function ((ref version readers data)) (record/get data 'state)))
    (error 'graph-records-shared))
'roller-failure-checks-passed
```
