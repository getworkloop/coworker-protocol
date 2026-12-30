# Watch a count across a relationship

Run `coworkers/bin/rbel test --dir areas/cwr live-derived-count`.
The queue publishes a count of pending tickets. The ticket supplies the
predicate. Sam watches by indexed title and Pat watches by identity.
Both can read the empty inbox. When Lee adds a ticket, Pat can see its
status but cannot follow its queue link. Sam cannot see the ticket
until assignment. Neither may receive a partial count.

```rbel example=live-derived-count
(do
  (require "~@/areas/cwp/compile-entity.rbel.md")
  (require "live-query.rbel.md")
  (set publication
    '((types
       ((ticket ((publisher local)
               (pin ((type_ref cwp://01940000-0000-7000-8000-000000000001)
                     (definition_ref cwp://01940000-0000-7000-8000-000000000001@01940000-0000-7000-8000-000000000011)))))
        (queue ((publisher local)
                  (pin ((type_ref cwp://01940000-0000-7000-8000-000000000002)
                        (definition_ref cwp://01940000-0000-7000-8000-000000000002@01940000-0000-7000-8000-000000000012)))
                  (fields ((title text)))
                  (indexes ((by-title ((keys (title))))))
                  (derived ((open-count ((type integer) (value (count (filter inbox pending?)))))))))
        (coworker ((publisher local)
                   (pin ((type_ref cwp://01940000-0000-7000-8000-000000000003)
                         (definition_ref cwp://01940000-0000-7000-8000-000000000003@01940000-0000-7000-8000-000000000013)))
                   (participant t) (fields nil))))))
    ids '((queue ((logical "01940000-0000-7000-8000-000000000004")
                    (revision "01940000-0000-7000-8000-000000000014")))
          (dispatcher ((logical "01940000-0000-7000-8000-000000000005")
                    (revision "01940000-0000-7000-8000-000000000015")))
          (agent ((logical "01940000-0000-7000-8000-000000000006")
                     (revision "01940000-0000-7000-8000-000000000016")))
          (observer ((logical "01940000-0000-7000-8000-000000000007")
                     (revision "01940000-0000-7000-8000-000000000017"))))
    allocate (function (owner key purpose) (record/get (record/get ids key) purpose))
    authored
    '((name ~ticket)
      (fields ((status (enum ready assigned done))))
      (relationships ((queue (one ~queue) (inverse (ordered-many inbox)))
                      (dispatcher (one ~coworker)) (agent (optional-one ~coworker))
                      (observer (optional-one ~coworker))))
      (derived ((pending? ((type boolean) (value (!= status (constant done)))))))
      (read-policy ((allow (dispatcher agent observer))
                    (fields (((status pending?) (dispatcher agent observer))))
                    (links ((queue (dispatcher agent)) (agent (dispatcher agent))
                            (dispatcher (dispatcher agent)) (observer (dispatcher agent))))))
      (mutations
       ((draft ((mode create) (input ((queue (ref ~queue)) (observer (optional (ref ~coworker)))))
                (allow (can-append? actor (input queue) inbox))
                (set ((status (constant ready))))
                (link ((dispatcher actor) (observer (input observer)) (queue (input queue))))))
        (assign ((mode update) (allow dispatcher) (input ((to (ref ~coworker))))
                 (require (and (= status (constant ready)) (participant? (input to))))
                 (set ((status (constant assigned)))) (link ((agent (input to))))))
        (complete ((mode update) (allow agent) (require (= status (constant assigned)))
                   (set ((status (constant done)))))))))
    schema (cwp/compile--entity authored publication allocate)
    config '((ref local) (runtime_ref here) (bindings ((lee app) (sam app) (pat app)))
             (grants ((manage lee (read-resource write-entities draft assign append-inbox))
                      (work sam (read-resource write-entities complete))
                      (review pat (read-resource write-entities complete)))))
    graph (cwr/initialize--graph config schema)
    lee (cwr/open--session graph 'lee) sam (cwr/open--session graph 'sam)
    pat (cwr/open--session graph 'pat) ticket '(local ticket 1)
    args '((queue (local queue 1)) (observer pat))
    pin (cwp/revision-ref (record/get (record/get schema 'types) 'queue))
    selection (list pin '(title text) '(open-count integer))
    direct (list 'entity-query '(id integer) selection)
    filtered (list 'entity-query '(where title) selection)
    worker nil observer nil dispatcher nil)
  (cwr/write--entities lee '(((local queue 1) ((title "Release") (inbox nil)) (lee sam pat))) '(manage))
  (set stop-worker (cwr/subscribe--entity-query sam '(work) filtered '((title "Release"))
                     (function (status checkpoint result) (bel/push result worker)))
       stop-review (cwr/subscribe--entity-query pat '(review) direct '((id 1))
                     (function (status checkpoint result) (bel/push result observer))))
  (cwr/mutate--entity lee ticket 'draft args '(manage))
  (cwr/mutate--entity lee ticket 'assign '((to sam)) '(manage))
  (list (reverse worker) (reverse observer)))
=> (((((title "Release") (open-count 0))) (((title "Release"))) (((title "Release") (open-count 1)))) (((title "Release") (open-count 0)) ((title "Release"))))

(do
  (set stop-dispatcher
    (cwr/subscribe--entity-query lee '(manage)
      (list 'entity-query '(id integer) (list pin '(open-count integer))) '((id 1))
      (function (status checkpoint result) (bel/push (list status checkpoint result) dispatcher))))
  (list (try reason (cwr/mutate--entity pat ticket 'complete nil '(review)) reason 'unexpected)
        (cwr/write--entities lee '(((local queue 2) ((title "Other") (inbox nil)) (lee))) '(manage))
        dispatcher (length worker) (length observer)))
=> (permission-denied 4 ((ok 3 ((open-count 1)))) 3 2)

(do
  (cwr/mutate--entity sam ticket 'complete nil '(work))
  (list (reverse dispatcher) (first worker) (length worker) (length observer)))
=> (((ok 3 ((open-count 1))) (ok 5 ((open-count 0)))) (((title "Release") (open-count 0))) 4 2)

(do
  (cwr/mutate--entity lee '(local ticket 2) 'draft args '(manage))
  (list (first dispatcher) (first worker) (length observer)))
=> ((ok 6 ((open-count 1))) (((title "Release"))) 2)

(do
  (cwr/mutate--entity lee '(local ticket 2) 'assign '((to sam)) '(manage))
  (list (length dispatcher) (first worker) (length worker) (length observer)))
=> (3 (((title "Release") (open-count 1))) 6 2)
```
