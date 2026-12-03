# Pack assembly acceptance checks

The same executable Text Adventuring pack creates two graphs with distinct
starting data. Installed handlers are instrumented to fail if assembly calls
them: graph readiness must not dispatch software or contact a provider.

```rbel code=assemble-two-adventures
(load "../../../areas/cwp/text-adventuring/instance-pocket-monster.rbel.md")

(set assembly-check/calls 0)
(set assembly-check/adapters
  (map (fn ((name mode handler))
         (list name mode
           (if (id mode 'session) nil
               (fn args
                 (set assembly-check/calls (+ 1 assembly-check/calls))
                 (err 'adapter-called-during-assembly)))))
       text-adventuring/local-adapters))
(set assembly-check/first
  (cwr/create-graph text-adventuring/pack pocket-monster/setup assembly-check/adapters))
(set assembly-check/second-setup
  (put 'ref '(second-adventure)
    (put 'parameters
      (list '((scenario "Explore an old forest.")
              (game_state ((scene "You stand beside an old oak tree.")))))
      pocket-monster/setup)))
(set assembly-check/second
  (cwr/create-graph text-adventuring/pack assembly-check/second-setup assembly-check/adapters))

(set assembly-check/you-first
  (cwr/open-session pocket-monster/runtime assembly-check/first 'you 'you-rbel-session))
(set assembly-check/gm-first
  (cwr/open-session pocket-monster/runtime assembly-check/first 'gm 'gm-person-integration))
(set assembly-check/gm-second
  (cwr/open-session pocket-monster/runtime assembly-check/second 'gm 'gm-person-integration))

(def assembly-check/read (session ref)
  (std/field (cwr/read-resource session ref 'latest '(gm-read-grant)) 'data))
(if (no (= "Explore an old forest."
           (std/field (assembly-check/read assembly-check/gm-second pocket-monster/scenario-ref) 'text)))
    (err 'second-scenario-not-used))
(if (= (assembly-check/read assembly-check/gm-first pocket-monster/scenario-ref)
       (assembly-check/read assembly-check/gm-second pocket-monster/scenario-ref))
    (err 'scenario-data-shared))
(if (no (= pocket-monster/scenario-ref (cwr/graph-resource-ref assembly-check/first 'scenario)))
    (err 'resource-export-missing))
(if (no (and (= 0 (car (cwr/demo-state assembly-check/first)))
             (= 0 (car (cwr/demo-state assembly-check/second)))
             (= 0 assembly-check/calls)))
    (err 'assembly-started-work))
```

A conversation created in the first graph advances only that graph's checkpoint.
Mutating its host-side copy of game state must not mutate the second graph or
the reusable setup data. Both use the same resource names within separate scopes.

```rbel code=graph-isolation
(set assembly-check/conversation
  (cwr/invoke assembly-check/you-first pocket-monster/conversations-ref
    'create--conversation nil '(you-invocation-grant)))
(if (no (and (= 1 (car (cwr/demo-state assembly-check/first)))
             (= 0 (car (cwr/demo-state assembly-check/second)))))
    (err 'graph-checkpoints-shared))
(set assembly-check/first-state
  (assembly-check/read assembly-check/gm-first pocket-monster/game-state-ref))
(set assembly-check/mutation (xar (car assembly-check/first-state) 'changed))
(if (no (= '((scene "You stand beside an old oak tree."))
           (assembly-check/read assembly-check/gm-second pocket-monster/game-state-ref)))
    (err 'initial-state-shared))
(if (get 'changed (std/field (std/field pocket-monster/setup 'parameters) 'game_state))
    (err 'setup-mutated))
(set assembly-check/first-inbox
  (assembly-check/read assembly-check/gm-first pocket-monster/@gm/inbox-ref))
(set assembly-check/inbox-mutation (xar (car assembly-check/first-inbox) 'changed))
(if (no (= '((items nil))
           (assembly-check/read assembly-check/gm-second pocket-monster/@gm/inbox-ref)))
    (err 'pack-template-data-shared))
```

Invalid setup or unavailable bindings must fail before graph creation returns.
Failure creates no sessions, modifies neither existing graph, and calls no
adapter. Unknown explicit resource references are rejected during expansion.

```rbel code=reject-invalid-assembly
(def assembly-check/reject (pack setup adapters)
  (let sessions cwr/demo-sessions
    (if (safe (list (cwr/create-graph pack setup adapters)))
        (err 'invalid-assembly-accepted))
    (if (no (id sessions cwr/demo-sessions)) (err 'failed-assembly-created-session))
    nil))

(assembly-check/reject text-adventuring/pack pocket-monster/setup
  (rem 'gm-codex assembly-check/adapters (fn (entry name) (id (car entry) name))))
(assembly-check/reject text-adventuring/pack
  (put 'parameters '(((scenario "Missing state"))) pocket-monster/setup) assembly-check/adapters)
(assembly-check/reject text-adventuring/pack
  (put 'parameters (list '((scenario 12) (game_state ((scene "Here"))))) pocket-monster/setup)
  assembly-check/adapters)
(assembly-check/reject text-adventuring/pack
  (put 'owner_ref '(unknown-coworker) pocket-monster/setup) assembly-check/adapters)
(assembly-check/reject text-adventuring/pack
  (put 'grants '(nil) pocket-monster/setup) assembly-check/adapters)
(assembly-check/reject text-adventuring/pack
  (put 'resource_refs '(((scenario duplicate) (game-state duplicate))) pocket-monster/setup)
  assembly-check/adapters)
(assembly-check/reject
  (put 'bindings '(((you unknown-integration) (gm gm-person-integration)
                    (roller roller-software-integration))) text-adventuring/pack)
  pocket-monster/setup assembly-check/adapters)
(set assembly-check/dangling-pack
  (put 'resources
    (list (put 'scenario
      (list '((data ((text (cwr/resource missing)))) (readers (gm))))
      (std/field text-adventuring/pack 'resources)))
    text-adventuring/pack))
(if (no (cwr/assembly-valid assembly-check/dangling-pack pocket-monster/setup assembly-check/adapters))
    (err 'dangling-ref-check-did-not-reach-expansion))
(assembly-check/reject assembly-check/dangling-pack pocket-monster/setup assembly-check/adapters)
(assembly-check/reject text-adventuring/pack pocket-monster/setup
  (put 'roller-software (list 'action 12) assembly-check/adapters))
(assembly-check/reject text-adventuring/pack pocket-monster/setup
  (put 'roller-software (list 'response (fn args nil)) assembly-check/adapters))
(if (no (and (= 0 assembly-check/calls)
             (= 1 (car (cwr/demo-state assembly-check/first)))
             (= 0 (car (cwr/demo-state assembly-check/second)))))
    (err 'failed-assembly-changed-existing-graphs))
'pack-assembly-checks-passed
```
