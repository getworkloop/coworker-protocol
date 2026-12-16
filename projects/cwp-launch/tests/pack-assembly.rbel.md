# Pack assembly acceptance checks

The same executable Text Adventuring pack creates two graphs with distinct
starting data. Installed handlers are instrumented to fail if assembly calls
them: graph readiness must not dispatch software or contact a provider.

```rbel code=assemble-two-adventures
(require "~@/areas/cwp/text-adventuring/instance-pocket-monster.rbel.md")
(set assembly-check/pack (cwp/compose--pack text-adventuring/pack))

(set assembly-check/calls 0)
(set assembly-check/adapters
  (map text-adventuring/local-adapters
       (fn ((name mode handler))
         (list name mode
           (if (id mode 'session) nil
               (fn args
                 (set assembly-check/calls (+ 1 assembly-check/calls))
                 (err 'adapter-called-during-assembly)))))))
(set assembly-check/first
  (cwr/create--graph assembly-check/pack (record/get pocket-monster/setup 'owner_ref) pocket-monster/setup assembly-check/adapters))
(set assembly-check/second-setup
  (put 'ref '(second-adventure)
    (put 'parameters
      (list (list (list 'scenario
        (put 'text '("Explore an old forest.")
          (put 'opening_scene '("You stand beside an old oak tree.")
            text-adventuring/pocket-monsters/scenario)))))
      pocket-monster/setup)))
(set assembly-check/second
  (cwr/create--graph assembly-check/pack (record/get assembly-check/second-setup 'owner_ref) assembly-check/second-setup assembly-check/adapters))

(set assembly-check/you-first
  (cwr/open--session assembly-check/first 'you 'you-rbel-session))
(set assembly-check/gm-first
  (cwr/open--session assembly-check/first 'gm 'gm-person-integration))
(set assembly-check/gm-second
  (cwr/open--session assembly-check/second 'gm 'gm-person-integration))

(let graph assembly-check/first
  (withs (session (cwr/open--session graph 'gm)
          ref pocket-monster/scenario-ref
          snapshot (cwr/read--resource-version session ref 0 '(gm-read-grant)))
    (if (not (= (cwr/read--resource session ref) (record/get snapshot 'data)))
        (err 'default-read-mismatch))
    (if (or (safe (list (cwr/read--resource session ref nil)))
            (safe (list (cwr/read--resource session ref '(unknown-grant))))
            (safe (list (cwr/open--session graph 'gm 'unknown-integration)))
            (safe (list (cwr/open--session graph 'unknown-participant))))
        (err 'unexpected-session-access))))

(if (safe (list (cwr/create--graph assembly-check/pack 'gm
                  pocket-monster/setup assembly-check/adapters)))
    (err 'conflicting-owner-accepted))

(if (not (= "Explore an old forest."
           (record/get (cwr/read--resource assembly-check/gm-second pocket-monster/scenario-ref '(gm-read-grant)) 'text)))
    (err 'second-scenario-not-used))
(if (= (cwr/read--resource assembly-check/gm-first pocket-monster/scenario-ref '(gm-read-grant))
       (cwr/read--resource assembly-check/gm-second pocket-monster/scenario-ref '(gm-read-grant)))
    (err 'scenario-data-shared))
(if (not (= pocket-monster/scenario-ref (cwr/get--graph-resource-ref assembly-check/first 'scenario)))
    (err 'resource-export-missing))
(if (not (and (= 0 (first (cwr/get--graph-state assembly-check/first)))
             (= 0 (first (cwr/get--graph-state assembly-check/second)))
             (= 0 assembly-check/calls)))
    (err 'assembly-started-work))
```

A conversation created in the first graph advances only that graph's checkpoint.
Mutating its host-side copy of game state must not mutate the second graph or
the reusable setup data. Both use the same resource names within separate scopes.

```rbel code=graph-isolation
(set assembly-check/conversation
  (cwr/invoke--action assembly-check/you-first pocket-monster/conversations-ref
    'create--conversation nil '(you-invocation-grant)))
(if (not (and (= 1 (first (cwr/get--graph-state assembly-check/first)))
             (= 0 (first (cwr/get--graph-state assembly-check/second)))))
    (err 'graph-checkpoints-shared))
(set assembly-check/first-state
  (cwr/read--resource assembly-check/gm-first pocket-monster/game-state-ref '(gm-read-grant)))
(set assembly-check/mutation (xar (first assembly-check/first-state) 'changed))
(if (not (= '((scene "You stand beside an old oak tree."))
           (cwr/read--resource assembly-check/gm-second pocket-monster/game-state-ref '(gm-read-grant))))
    (err 'initial-state-shared))
(if (not (= (record/get text-adventuring/pocket-monsters/scenario 'opening_scene)
           (record/get (record/get (record/get pocket-monster/setup 'parameters) 'scenario) 'opening_scene)))
    (err 'setup-mutated))
(set assembly-check/first-inbox
  (cwr/read--resource assembly-check/gm-first pocket-monster/@gm/inbox-ref '(gm-read-grant)))
(set assembly-check/inbox-mutation (xar (first assembly-check/first-inbox) 'changed))
(if (not (= '((items nil))
           (cwr/read--resource assembly-check/gm-second pocket-monster/@gm/inbox-ref '(gm-read-grant))))
    (err 'pack-template-data-shared))
```

Invalid setup or unavailable bindings must fail before graph creation returns.
Failure creates no sessions, modifies neither existing graph, and calls no
adapter. Unknown explicit resource references are rejected during expansion.

```rbel code=reject-invalid-assembly
(def assembly-check/reject (pack setup adapters)
  (let sessions cwr/demo-sessions
    (if (safe (list (cwr/create--graph pack (record/get setup 'owner_ref) setup adapters)))
        (err 'invalid-assembly-accepted))
    (if (not (id sessions cwr/demo-sessions)) (err 'failed-assembly-created-session))
    nil))

(assembly-check/reject assembly-check/pack pocket-monster/setup
  (bel/rem 'gm-codex assembly-check/adapters (fn (entry name) (id (first entry) name))))
(assembly-check/reject assembly-check/pack
  (put 'parameters '(((scenario "Missing state"))) pocket-monster/setup) assembly-check/adapters)
(assembly-check/reject assembly-check/pack
  (put 'parameters '(((scenario 12))) pocket-monster/setup)
  assembly-check/adapters)
(assembly-check/reject assembly-check/pack
  (put 'owner_ref '(unknown-coworker) pocket-monster/setup) assembly-check/adapters)
(assembly-check/reject assembly-check/pack
  (put 'grants '(nil) pocket-monster/setup) assembly-check/adapters)
(assembly-check/reject assembly-check/pack
  (put 'resource_refs '(((scenario duplicate) (game-state duplicate))) pocket-monster/setup)
  assembly-check/adapters)
(assembly-check/reject
  (put 'bindings '(((you unknown-integration) (gm gm-person-integration)
                    (roller/coworker roller/coworker/integration/software))) assembly-check/pack)
  pocket-monster/setup assembly-check/adapters)
(set assembly-check/dangling-pack
  (put 'resources
    (list (put 'scenario
      (list '((data ((text (cwr/resource missing)))) (readers (gm))))
      (record/get assembly-check/pack 'resources)))
    assembly-check/pack))
(if (not (cwr/assembly-valid? assembly-check/dangling-pack pocket-monster/setup assembly-check/adapters))
    (err 'dangling-ref-check-did-not-reach-expansion))
(assembly-check/reject assembly-check/dangling-pack pocket-monster/setup assembly-check/adapters)
(assembly-check/reject assembly-check/pack pocket-monster/setup
  (put 'cwr/adapters/software (list 'action 12) assembly-check/adapters))
(assembly-check/reject assembly-check/pack pocket-monster/setup
  (put 'cwr/adapters/software (list 'response (fn args nil)) assembly-check/adapters))
(if (not (and (= 0 assembly-check/calls)
             (= 1 (first (cwr/get--graph-state assembly-check/first)))
             (= 0 (first (cwr/get--graph-state assembly-check/second)))))
    (err 'failed-assembly-changed-existing-graphs))
(set assembly-check/configuration (first pocket-monster/graph))
(if (safe (list (pocket-monster/add-coworkers pocket-monster/setup-owner)))
    (err 'duplicate-custom-coworker-accepted))
(if (not (id assembly-check/configuration (first pocket-monster/graph)))
    (err 'failed-extension-changed-graph))
(if (safe (list (cwr/extend--graph assembly-check/gm-second nil nil nil)))
    (err 'non-owner-extension-accepted))
(if (safe (list (cwr/extend--graph assembly-check/you-first nil nil nil)))
    (err 'running-graph-extension-accepted))
(if (not (= 0 (first (cwr/get--graph-state pocket-monster/graph))))
    (err 'custom-setup-started-play))
'pack-assembly-checks-passed
```
