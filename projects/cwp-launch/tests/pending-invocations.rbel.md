# Pending invocation execution boundaries

These checks extend the [person-backed walkthrough](../../../areas/cwp/text-adventuring/invocation-person.rbel.md)
with rejected identities, integration bindings, completion authority, and repeated
receives. They run in memory with no external provider.

```rbel code=pending-boundaries
(require "~@/areas/cwp/text-adventuring/invocation-person.rbel.md")

(set pending-check/request '((request_id "another-roll") (input ((sides 20) (seed 7)))))
(set pending-check/invocation
  (cwr/request--invocation person-example/caller 'roller/coworker 'roll--die
    pending-check/request '(you-roll)))
(set pending-check/checkpoint (first (cwr/get--graph-state person-example/graph)))
(if (not (= pending-check/invocation
  (cwr/request--invocation person-example/caller 'roller/coworker 'roll--die
    pending-check/request '(you-roll)))) (err 'pending-request-duplicated))
(if (safe (list (cwr/submit--result person-example/caller pending-check/invocation
  '((submission_id "caller-answer") (result ((value 8)))) '(you-complete))))
    (err 'caller-completed-executor-work))
(if (safe (list (cwr/submit--result person-example/executor pending-check/invocation
  '((submission_id "early-answer") (result ((value 8)))) '(roller-work))))
    (err 'unreceived-work-completed))
(if (safe (list (cwr/submit--result person-example/executor pending-check/invocation
  '((submission_id "ungranted-answer") (result ((value 8)))) nil)))
    (err 'missing-completion-grant-accepted))
(if (safe (list (cwr/receive--invocation person-example/executor pending-check/invocation nil)))
    (err 'missing-execution-grant-accepted))
(if (not (= pending-check/checkpoint (first (cwr/get--graph-state person-example/graph))))
    (err 'rejected-operation-changed-pending-work))
```

The demo session registry also supports integrations declared for conversation
responses. Configure a second Roller integration through that existing mechanism;
its session is valid, but it is not this invocation's selected executor route.

```rbel code=wrong-integration
(set pending-check/configuration
  (bel/xar person-example/graph
    (put 'software_responses
      (list (list (list '(roller/coworker other-repl) (function args nil))))
      (first person-example/graph))))
(set pending-check/other-session
  (cwr/open--session person-example/graph 'roller/coworker 'other-repl))
(if (safe (list (cwr/receive--invocation pending-check/other-session
                  pending-check/invocation '(roller-work))))
    (error 'wrong-integration-received-work))
(if (safe (list (cwr/submit--result pending-check/other-session pending-check/invocation
  '((submission_id "other-integration-answer") (result ((value 8)))) '(roller-work))))
    (error 'wrong-integration-completed-work))
(if (not (= pending-check/checkpoint (first (cwr/get--graph-state person-example/graph))))
    (error 'wrong-integration-changed-work))
```

A valid receive is a separate state transition. Receiving again reads the
context. A rejected submission is recoverable by its ID without adding another
outcome; successful completion then closes the same invocation.

```rbel code=receive-and-correct
(set pending-check/context
  (cwr/receive--invocation person-example/executor pending-check/invocation '(roller-work)))
(set pending-check/checkpoint (first (cwr/get--graph-state person-example/graph)))
(if (not (= pending-check/context
  (cwr/receive--invocation person-example/executor pending-check/invocation '(roller-work))))
    (error 'receive-context-changed))
(if (not (= pending-check/checkpoint (first (cwr/get--graph-state person-example/graph))))
    (error 'receive-replayed))
(set pending-check/rejection
  (cwr/submit--result person-example/executor pending-check/invocation
    '((submission_id "invalid-1") (result ((value 0)))) '(roller-work)))
(set pending-check/checkpoint (first (cwr/get--graph-state person-example/graph)))
(if (not (= pending-check/rejection
  (cwr/submit--result person-example/executor pending-check/invocation
    '((submission_id "invalid-1") (result ((value 0)))) '(roller-work))))
    (error 'rejection-receipt-changed))
(if (not (= pending-check/checkpoint (first (cwr/get--graph-state person-example/graph))))
    (error 'rejected-submission-replayed))
(set pending-check/completed
  (cwr/submit--result person-example/executor pending-check/invocation
    '((submission_id "valid-2") (result ((value 8)))) '(roller-work)))
(if (not (record/get pending-check/completed 'complete)) (error 'corrected-work-not-completed))
(set pending-check/checkpoint (first (cwr/get--graph-state person-example/graph)))
(if (safe (list (cwr/receive--invocation person-example/executor pending-check/invocation
                  '(roller-work)))) (error 'completed-work-received-again))
(if (not (= pending-check/checkpoint (first (cwr/get--graph-state person-example/graph))))
    (error 'completed-work-reopened))
'pending-boundary-checks-passed
```
