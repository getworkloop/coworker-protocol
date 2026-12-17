# Roller: one action from request to outcome

This walkthrough exercises the [CWR action lifecycle](../../cwr/cwr.rbel.md#action-lifecycle)
through the [in-memory runtime](../../cwr/runtime.rbel.md). One caller requests a
repeatable dice roll, inspects the completed records, and then makes a request
without a sufficient grant. No model or external service is used.

From the repository root, run:

```sh
nix develop -c ./coworkers/bin/rbel areas/cwp/text-adventuring/invocation-roller.rbel.md
```

## Create the graph and open a session

The graph configures the caller and Roller, one action contract and software
integration, and operation grants. The counter makes executor dispatch visible:
a denied request and repeated inspection must leave it unchanged. The handler
also checks that it receives a running invocation under Roller's session.

```rbel code=roller-graph
(namespace nil)
(require "~@/areas/cwr/adapters/software.rbel.md")
(require "~@/areas/cwr/runtime.rbel.md")
(require "coworker-roller-software.rbel.md")

(set roller-example/executions 0)
(define-function roller-example/execute (session invocation input)
  (let (actor graph) (cwr/resolve--session session)
    (let data (cwr/read--resource session invocation '(roller-read))
      (if (not (and (identical? actor 'roller/coworker) (identical? 'running (record/get data 'state))))
          (error 'executor-context-missing))
      (set roller-example/executions (+ 1 roller-example/executions))
      (text-adventuring/roll-action session invocation input))))

(set roller-example/pack
  (cwp/define--pack
    (list '(ref roller-pack)
          (list 'coworkers
            (list
              (cwp/define--coworker
                '((ref you) (integrations ((repl rbel-session session)))
                  (default_integration repl)))
              (cwp/define--coworker
                (list '(ref roller/coworker)
                      (list 'actions (list (list 'roll--die text-adventuring/roll-contract)))
                      '(integrations ((roller/coworker/integration/software cwr/adapters/software action)))
                      '(default_integration roller/coworker/integration/software)
                      (list 'action_bindings
                        (list (list 'roller/coworker/integration/software 'roll--die roller-example/execute)))))))
          '(parameters nil) '(resources nil)
          '(capabilities (read-resource roll--die execute--invocation complete--invocation)))))
(set roller-example/setup
  '((ref roller-lifecycle) (runtime_ref local-runtime) (owner_ref you)
    (parameters nil)
    (grants ((you-read you (read-resource)) (you-roll you (roll--die))
             (roller-read roller/coworker (read-resource))
             (roller-execute roller/coworker (execute--invocation complete--invocation))))
    (execution_grants (((roller/coworker roller/coworker/integration/software) (roller-execute))))))
(set roller-example/adapters
  (list '(rbel-session session nil) (list 'cwr/adapters/software 'action cwr/adapters/software/run--action)))
(set roller-example/graph
  (cwr/create--graph roller-example/pack (record/get roller-example/setup 'owner_ref) roller-example/setup roller-example/adapters))
(set roller-example/session
  (cwr/open--session roller-example/graph 'you 'repl))

(define-function roller-example/read (ref)
  (cwr/read--resource roller-example/session ref '(you-read)))
```

## Request the roll

The target and action are supplied separately from the typed action input.
The required integration must match the installed software binding. The request
returns a pending invocation ref. A separate executor call runs the software
and submits its result; the final outcome contains the die value.

```rbel code=request-roll
(set roller-example/request
  '((request_id "roll-1")
    (required_execution_integration_ref roller/coworker/integration/software)
    (input ((sides 20) (seed 7)))))
(set roller-example/invocation
  (cwr/request--invocation roller-example/session 'roller/coworker 'roll--die
    roller-example/request '(you-roll)))
(if (not (and (identical? 'pending (record/get (roller-example/read roller-example/invocation) 'state))
               (= 0 roller-example/executions)
               (not (safe (cwr/await--outcome roller-example/session roller-example/invocation)))))
    (error 'request-executed-before-dispatch))
(set roller-example/executor-session
  (cwr/open--session roller-example/graph 'roller/coworker 'roller/coworker/integration/software))
(set roller-example/execution
  (cwr/run--invocation roller-example/executor-session roller-example/invocation '(roller-execute)))
(set roller-example/outcome
  (cwr/await--outcome roller-example/session roller-example/invocation))
```

```rbel example=completed-roll
roller-example/invocation
=> (roller-lifecycle invocation 1)

(filter (roller-example/read roller-example/invocation)
      (fn (entry) (contains? '(state caller_ref target_ref action input executor_ref execution_integration_ref)
        (first entry))))
=> ((state completed) (execution_integration_ref roller/coworker/integration/software) (executor_ref roller/coworker)
    (caller_ref you) (target_ref roller/coworker) (action roll--die)
    (input ((sides 20) (seed 7))))

(roller-example/read roller-example/outcome)
=> ((status_code 200) (complete t)
    (invocation_ref (roller-lifecycle invocation 1)) (checkpoint_ref 4)
    (result ((value 8))))

roller-example/executions
=> 1
```

## Inspect admission without repeating execution

Checkpoint 1 contains the pending attempt before selection or execution. The
latest record is completed. Repeating the same request recovers its original
invocation; reading either version does not roll again.

```rbel example=inspect-and-recover
(record/get
  (record/get (cwr/read--resource-version roller-example/session roller-example/invocation
                1 '(you-read)) 'data)
  'state)
=> pending

(cwr/request--invocation roller-example/session 'roller/coworker 'roll--die
  roller-example/request '(you-roll))
=> (roller-lifecycle invocation 1)

(record/get (roller-example/read roller-example/invocation) 'final_outcome_ref)
=> (roller-lifecycle outcome 4)

roller-example/executions
=> 1
```

## Deny a request before execution

The second request has valid dice input but supplies only a read grant. The
runtime records the attempt and a final permission-denied outcome. It selects
no executor and performs no roll.

```rbel code=deny-roll
(set roller-example/denied
  (cwr/request--invocation roller-example/session 'roller/coworker 'roll--die
    '((request_id "denied-1") (input ((sides 20) (seed 7)))) '(you-read)))
```

```rbel example=denied-roll
(roller-example/read (cwr/await--outcome roller-example/session roller-example/denied))
=> ((status_code 403) (complete t)
    (invocation_ref (roller-lifecycle invocation 5)) (checkpoint_ref 6)
    (result ((reason permission-denied))))

(record/get (roller-example/read roller-example/denied) 'execution_integration_ref)
=> nil

roller-example/executions
=> 1
```

The same contract and handler are configured in the
[Pocket Monsters graph](./instance-pocket-monster-fixture.rbel.md). Its game
master's dice request uses this dispatcher and links the roll invocation to
the parent response. This walkthrough explicitly runs the software after admission using fixture
capability grants. A [person-backed turn](./invocation-person.rbel.md) leaves
work pending until a person submits its result. Full policy evaluation remains
separate work.

## Verify the lifecycle

Normal document execution skips illustrative example fences. These checks run
as code, so the command above fails if the stored relationships, denial, or
execution count differ from the walkthrough. Checks read existing records;
they do not dispatch more work.

```rbel code=verify-roller-lifecycle
(let completed (roller-example/read roller-example/invocation)
  (if (not (and (identical? 'completed (record/get completed 'state))
               (identical? 'you (record/get completed 'caller_ref))
               (identical? 'roller/coworker (record/get completed 'executor_ref))
               (identical? 'roller/coworker/integration/software (record/get completed 'execution_integration_ref))
               (= '((sides 20) (seed 7)) (record/get completed 'input))
               (= roller-example/outcome (record/get completed 'final_outcome_ref))))
      (error 'incorrect-completed-invocation)))
(let result (roller-example/read roller-example/outcome)
  (if (not (and (= 200 (record/get result 'status_code))
               (record/get result 'complete)
               (= roller-example/invocation (record/get result 'invocation_ref))
               (= 8 (record/get (record/get result 'result) 'value))))
      (error 'incorrect-roll-outcome)))
(if (not (identical? 'pending
  (record/get (record/get (cwr/read--resource-version roller-example/session
    roller-example/invocation 1 '(you-read)) 'data) 'state)))
    (error 'admission-not-retained))
(let denied (roller-example/read
              (cwr/await--outcome roller-example/session roller-example/denied))
  (if (not (and (= 403 (record/get denied 'status_code))
               (identical? 'permission-denied (record/get (record/get denied 'result) 'reason))
               (not (record/get (roller-example/read roller-example/denied)
                              'execution_integration_ref))))
      (error 'denial-executed)))
(if (not (= roller-example/invocation
           (cwr/request--invocation roller-example/session 'roller/coworker 'roll--die
             roller-example/request '(you-roll))))
    (error 'duplicate-invocation))
(set roller-example/final-checkpoint (first (cwr/get--graph-state roller-example/graph)))
(if (not (= roller-example/outcome
  (cwr/run--invocation roller-example/executor-session roller-example/invocation '(roller-execute))))
    (error 'completed-software-result-changed))
(if (not (= roller-example/final-checkpoint (first (cwr/get--graph-state roller-example/graph))))
    (error 'completed-software-work-replayed))
(if (not (= 1 roller-example/executions)) (error 'unexpected-roll-dispatch))
'roller-lifecycle-passed
```
