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
'shared-software-adapter-checks-passed
```
