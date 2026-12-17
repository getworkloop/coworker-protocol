# A person completes a pending invocation

This example uses the same dice contract as the [software Roller](./invocation-roller.rbel.md).
A person supplies the answer through the REPL. Requesting the action returns
pending work; the person receives its input and submits a result later. No
software handler or AI provider executes the action.

Run the complete demonstration, including its checks, from the repository root:

```sh
nix develop -c ./coworkers/bin/rbel areas/cwp/text-adventuring/invocation-person.rbel.md
```

In a REPL, submit the code blocks one at a time to pause between requesting,
receiving, and completing the work.

## Configure caller and executor

The caller can request a roll and read its records. Roller has execution and
completion grants. Both sessions represent the same person operating as two
coworkers; the runtime derives authorship from the chosen session. Giving the
caller a completion capability alone must not let it impersonate Roller.

```rbel code=person-graph
(namespace nil)
(require "~@/areas/cwr/runtime.rbel.md")
(require "coworker-roller-software.rbel.md")

(set person-example/pack
  (cwp/define--pack
    (list '(ref person-pack)
          (list 'coworkers
            (list
              (cwp/define--coworker
                '((ref you) (integrations ((repl rbel-session session)))
                  (default_integration repl)))
              (cwp/define--coworker
                (list '(ref roller/coworker)
                      (list 'actions (list (list 'roll--die text-adventuring/roll-contract)))
                      '(integrations ((roller/coworker/integration/person rbel-session session)))
                      '(default_integration roller/coworker/integration/person)))))
          '(parameters nil) '(resources nil)
          '(capabilities (read-resource roll--die complete--invocation execute--invocation)))))
(set person-example/setup
  '((ref person-lifecycle) (runtime_ref local-runtime) (owner_ref you) (parameters nil)
    (grants ((you-read you (read-resource)) (you-roll you (roll--die))
             (you-complete you (complete--invocation))
             (roller-work roller/coworker (execute--invocation complete--invocation))))))
(set person-example/adapters '((rbel-session session nil)))
(set person-example/graph
  (cwr/create--graph person-example/pack (record/get person-example/setup 'owner_ref) person-example/setup person-example/adapters))
(set person-example/caller
  (cwr/open--session person-example/graph 'you 'repl))
(set person-example/executor
  (cwr/open--session person-example/graph 'roller/coworker 'roller/coworker/integration/person))
(define-function person-example/read (ref)
  (cwr/read--resource person-example/caller ref '(you-read)))
```

## Request and inspect pending work

The runtime checks the caller's roll grant and selects the person integration.
It returns the invocation ref without running the action or creating a final
outcome. Reading pending work does not start it.

```rbel code=request-person-roll
(set person-example/request
  '((request_id "person-roll-1")
    (required_execution_integration_ref roller/coworker/integration/person)
    (input ((sides 20) (seed 7)))))
(set person-example/invocation
  (cwr/request--invocation person-example/caller 'roller/coworker 'roll--die
    person-example/request '(you-roll)))
(if (not (identical? 'pending (record/get (person-example/read person-example/invocation) 'state)))
    (error 'request-did-not-remain-pending))
(if (safe (cwr/await--outcome person-example/caller person-example/invocation))
    (error 'pending-work-has-final-outcome))
```

```rbel example=pending-person-roll
(record/get (person-example/read person-example/invocation) 'execution_integration_ref)
=> roller/coworker/integration/person

(record/get (person-example/read person-example/invocation) 'state)
=> pending
```

## Receive the invocation as Roller

The executor's own session receives the recorded action input and context. This
marks the invocation running, and returns the same invocation identity. Repeated
receives of running work only read its context.

```rbel code=receive-person-roll
(set person-example/context
  (cwr/receive--invocation person-example/executor person-example/invocation '(roller-work)))
(if (not (= '((sides 20) (seed 7)) (record/get person-example/context 'input)))
    (error 'wrong-executor-input))
(if (not (= person-example/invocation (record/get person-example/context 'invocation_ref)))
    (error 'wrong-executor-invocation))
```

## Submit and correct a result

The person first supplies 9, an in-range value that disagrees with the seeded result of 8. Its rejection is an outcome, but it
does not complete the invocation. A corrected submission uses a new ID. The
runtime accepts the valid result and records final completion.

```rbel code=submit-person-roll
(set person-example/invalid
  (cwr/submit--result person-example/executor person-example/invocation
    '((submission_id "answer-1") (result ((value 9)))) '(roller-work)))
(if (record/get person-example/invalid 'complete) (error 'invalid-result-completed-work))
(if (record/get (person-example/read person-example/invocation) 'final_outcome_ref)
    (error 'rejection-closed-invocation))
(if (not (= 400 (record/get (person-example/read (record/get person-example/invalid 'outcome_ref))
                        'status_code)))
    (error 'missing-rejection-outcome))
(set person-example/result
  '((submission_id "answer-2") (result ((value 8)))))
(set person-example/completed
  (cwr/submit--result person-example/executor person-example/invocation
    person-example/result '(roller-work)))
(set person-example/outcome
  (cwr/await--outcome person-example/caller person-example/invocation))
(if (not (and (record/get person-example/completed 'complete)
             (= person-example/outcome (record/get person-example/completed 'outcome_ref))
             (= 8 (record/get (record/get (person-example/read person-example/outcome) 'result) 'value))
             (= 2 (length (record/get (person-example/read person-example/invocation) 'outcome_refs)))))
    (error 'incorrect-person-completion))
```

```rbel example=completed-person-roll
(record/get (person-example/read person-example/invocation) 'state)
=> completed

(record/get (record/get (person-example/read person-example/outcome) 'result) 'value)
=> 8
```

## Verify identity and duplicate protection

A repeated submission recovers the original receipt. A different answer under
that ID conflicts, and a new answer after completion is rejected. Even with a
completion grant, the caller cannot complete work assigned to Roller. These
attempts must leave the graph checkpoint unchanged.

```rbel code=verify-person-completion
(set person-example/checkpoint (first (cwr/get--graph-state person-example/graph)))
(if (not (= person-example/completed
  (cwr/submit--result person-example/executor person-example/invocation
    person-example/result '(roller-work))))
    (error 'completion-replayed))
(if (safe (list (cwr/submit--result person-example/executor person-example/invocation
  '((submission_id "answer-2") (result ((value 9)))) '(roller-work))))
    (error 'changed-submission-accepted))
(if (safe (list (cwr/submit--result person-example/executor person-example/invocation
  '((submission_id "answer-3") (result ((value 9)))) '(roller-work))))
    (error 'completed-work-reopened))
(if (safe (list (cwr/submit--result person-example/caller person-example/invocation
  '((submission_id "forged-answer") (result ((value 8)))) '(you-complete))))
    (error 'wrong-executor-accepted))
(if (not (= person-example/checkpoint (first (cwr/get--graph-state person-example/graph))))
    (error 'repeated-or-rejected-submit-changed-graph))
'person-lifecycle-passed
```

The runtime retains graph and invocation state only for this process. Pending
work survives later calls in the same REPL, not a restart. `await-outcome`
currently reads the final outcome or reports that it is unavailable; it does
not block or dispatch work. The older conversation response operations retain
their existing interfaces. A native or AI adapter can use the same executor
receive/submit boundary; connecting one is subsequent work.
