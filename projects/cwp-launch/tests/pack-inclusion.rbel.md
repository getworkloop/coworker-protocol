# Named pack inclusion checks

The including pack chooses each namespace. The same Roller pack supplies two
coworkers, each with its own integration, setup parameter, and state resource.
Both use the host's shared software adapter and the unchanged dice handler.

```rbel code=named-inclusion-declarations
(require "~@/areas/cwr/runtime.rbel.md")
(require "~@/areas/cwr/adapters/software.rbel.md")
(require "~@/areas/cwp/roller/pack.rbel.md")
(set inclusion-check/local
  (cwp/define--pack
    (put 'parameters '(((title text)))
      (put 'resources
        '(((state ((data ((literal coworker)
                         (actor (cwp/ref coworker))
                         (external (cwp/ref sales/steve))
                         (self (cwr/resource state))
                         (title (cwr/parameter title))))
                   (readers (coworker))))))
        (put 'required_grants
          '(((work coworker (execute--invocation complete--invocation)))) roller/pack)))))
(set inclusion-check/pack
  (cwp/define--pack
    (list '(ref two-rollers)
          (list 'includes (list (list 'combat inclusion-check/local)
                                (list 'loot inclusion-check/local)))
          (list 'coworkers
            (list (cwp/define--coworker
              '((ref you) (integrations ((repl rbel-session session)))
                (default_integration repl))))))))
(set inclusion-check/combined (cwp/compose--pack inclusion-check/pack))
(if (not (and (= '(you combat/coworker loot/coworker)
                  (record/get inclusion-check/combined 'coworkers))
             (= '(read-resource roll--die execute--invocation complete--invocation)
                (record/get inclusion-check/combined 'capabilities))
             (= 2 (length (record/get inclusion-check/combined 'actions)))
             (all? (rest (record/get inclusion-check/combined 'integrations)) (function (entry) (identical? 'cwr/adapters/software (third entry))))
             (all? (record/get inclusion-check/combined 'action_bindings) (function (entry) (identical? roller/roll-action (second (drop entry 2)))))
             (identical? roller/coworker (first (record/get roller/pack 'coworkers)))))
    (error 'named-inclusion-changed-shared-values))
```

Instance setup supplies namespaced parameter values and grants. Reading each
state resource shows that marked edges follow its namespace, while the literal
symbol `coworker`, the shared external edge, and field names keep their values.

```rbel code=named-inclusion-graph
(set inclusion-check/setup
  '((ref named-rolls) (runtime_ref named-runtime) (owner_ref you)
    (parameters ((combat/title "Combat") (loot/title "Loot")))
    (grants ((you-read you (read-resource)) (you-roll you (roll--die))
             (combat/read combat/coworker (read-resource))
             (combat/work combat/coworker (execute--invocation complete--invocation))
             (loot/read loot/coworker (read-resource))
             (loot/work loot/coworker (execute--invocation complete--invocation))))
    (execution_grants
      (((combat/coworker combat/coworker/integration/software) (combat/work))
       ((loot/coworker loot/coworker/integration/software) (loot/work))))))
(set inclusion-check/calls 0)
(define-function inclusion-check/adapter (handler session invocation input)
  (set inclusion-check/calls (+ 1 inclusion-check/calls))
  (cwr/adapters/software/run--action handler session invocation input))
(set inclusion-check/graph
  (cwr/create--graph inclusion-check/pack 'you inclusion-check/setup
    (list '(rbel-session session nil)
          (list 'cwr/adapters/software 'action inclusion-check/adapter))))
(if (not (= 0 inclusion-check/calls)) (error 'inclusion-executed-software))
(set inclusion-check/caller (cwr/open--session inclusion-check/graph 'you 'repl))
(define-function inclusion-check/play (actor integration work read-grant state-slot title seed expected)
  (with (executor (cwr/open--session inclusion-check/graph actor integration)
          state-ref (cwr/get--graph-resource-ref inclusion-check/graph state-slot)
          state (cwr/read--resource executor state-ref (list read-grant))
          coworker (cwr/read--resource executor actor (list read-grant))
          invocation
            (cwr/request--invocation inclusion-check/caller actor 'roll--die
              (list (list 'request_id title)
                    (list 'required_execution_integration_ref integration)
                    (list 'input (list '(sides 20) (list 'seed seed)))) '(you-roll))
          outcome (cwr/run--invocation executor invocation (list work))
          result (cwr/read--resource inclusion-check/caller outcome '(you-read))
          attempt (cwr/read--resource inclusion-check/caller invocation '(you-read)))
    (if (not (and (= actor (record/get coworker 'ref))
                 (record/get (record/get coworker 'actions) 'roll--die)
                 (= integration (record/get coworker 'default_integration))
                 (= integration (first (first (record/get coworker 'integrations))))
                 (= actor (record/get state 'actor))
                 (= 'coworker (record/get state 'literal))
                 (= 'sales/steve (record/get state 'external))
                 (= state-ref (record/get state 'self))
                 (= title (record/get state 'title))
                 (= 200 (record/get result 'status_code))
                 (= expected (record/get (record/get result 'result) 'value))
                 (= actor (record/get attempt 'executor_ref))
                 (= integration (record/get attempt 'execution_integration_ref))))
        (error 'named-inclusion-routed-incorrectly))
    (cwr/run--invocation executor invocation (list work))
    nil))
(inclusion-check/play 'combat/coworker 'combat/coworker/integration/software
                      'combat/work 'combat/read 'combat/state "Combat" 7 8)
(inclusion-check/play 'loot/coworker 'loot/coworker/integration/software
                      'loot/work 'loot/read 'loot/state "Loot" 11 12)
(if (not (= 2 inclusion-check/calls)) (error 'named-inclusion-repeated-work))
```

Nested packs extend the chosen path. Duplicate namespaces and independently
declared identities at the same path fail; distinct namespaces remain separate.

```rbel code=named-inclusion-conflicts
(set inclusion-check/nested
  (cwp/define--pack
    (list '(ref nested-rolls) (list 'includes (list (list 'rules inclusion-check/pack))))))
(if (not (= '(rules/you rules/combat/coworker rules/loot/coworker)
           (record/get (cwp/compose--pack inclusion-check/nested) 'coworkers)))
    (error 'nested-inclusion-lost-scope))
(set inclusion-check/nested-data
  (record/get (record/get (record/get (cwp/compose--pack inclusion-check/nested) 'resources)
                                 'rules/combat/state) 'data))
(if (not (and (= 'rules/combat/coworker (record/get inclusion-check/nested-data 'actor))
             (= 'coworker (record/get inclusion-check/nested-data 'literal))
             (= 'sales/steve (record/get inclusion-check/nested-data 'external))
             (= '(cwr/resource rules/combat/state) (record/get inclusion-check/nested-data 'self))
             (= '(cwr/parameter rules/combat/title) (record/get inclusion-check/nested-data 'title))))
    (error 'nested-inclusion-rewrote-data-incorrectly))
(define-function inclusion-check/reject (declaration)
  (if (safe (list (cwp/define--pack declaration))) (error 'pack-conflict-accepted)))
(inclusion-check/reject
  (list '(ref duplicate-namespace)
        (list 'includes (list (list 'dice roller/pack) (list 'dice roller/pack)))))
(inclusion-check/reject
  (list '(ref conflicting-coworker) (list 'includes (list (list 'dice roller/pack)))
        (list 'coworkers
          (list (cwp/define--coworker
            '((ref dice/coworker) (integrations ((conflicting-repl rbel-session session)))
              (default_integration conflicting-repl)))))))
(inclusion-check/reject
  (list '(ref conflicting-integration) (list 'includes (list (list 'dice roller/pack)))
        (list 'coworkers
          (list (cwp/define--coworker
            '((ref another)
              (integrations ((dice/coworker/integration/software rbel-session session)))
              (default_integration dice/coworker/integration/software)))))))
(inclusion-check/reject '((ref malformed-includes) (includes invalid)))
(inclusion-check/reject (list '(ref unnamed-include) (list 'includes (list roller/pack))))
(set inclusion-check/cycle (list '(ref cycle) '(includes nil)))
(bel/xar (rest (get 'includes inclusion-check/cycle)) (list (list 'again inclusion-check/cycle)))
(inclusion-check/reject inclusion-check/cycle)
'pack-inclusion-checks-passed
```
