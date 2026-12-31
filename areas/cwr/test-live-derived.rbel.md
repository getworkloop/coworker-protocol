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

; Compare the opt-in subscription to fresh authorized reads, including
; hidden children, restored field visibility and changed membership.
(do
  (set child-pin (cwp/revision-ref (record/get (record/get schema 'types) 'ticket))
       edge (cwp/revision-ref (first (record/get schema 'relationships)))
       nested (list 'entity-query '(id integer)
                (list pin '(title text) '(open-count integer)
                  (list 'inbox 'ordered-many edge 'queue
                    (list child-pin '(status (enum ready assigned done))))))
       snapshot nil deliveries nil
       cancel-rows (cwr/subscribe--entity-query sam '(work) nested '((id 1))
         (function (status at payload)
           (bel/push status deliveries)
           (set snapshot (cwr/apply--query-event snapshot status at payload))) t)
       verify-rows (function ()
                     (unless (= (second snapshot)
                                (cwr/execute--entity-query sam '(work) nested '((id 1))))
                       (error 'rows-diverged))))
  (verify-rows)
  (list (first snapshot) deliveries))
=> (7 (ok))

; Compare each delivery, including its checkpoint, with an independent
; one-shot projection for each reader. Check silence on equal results.
(do
  (set count-query (list 'entity-query '(id integer) (list pin '(open-count integer)))
       watch (function (session grants)
               (with (events nil expected nil
                      cancel (cwr/subscribe--entity-query session grants count-query '((id 1))
                               (function (status at row) (bel/push (list status at row) events))))
                 (function (action)
                   (if (= action 'cancel) (cancel)
                       (let value (cwr/execute--entity-query session grants count-query '((id 1)))
                         (when (or (not expected) (not (= value (third (first expected)))))
                           (bel/push (list 'ok (first (cwr/get--graph-state graph)) value) expected))
                         (unless (= expected events) (error 'live-count-diverged))
                         value)))))
       a (watch lee '(manage)) b (watch sam '(work))
       check (function () (list (a 'read) (b 'read)))
       saved (first (cwr/latest-entry graph ticket))
       data (third (rest saved))
       update-ticket (function (fields readers)
                       (cwr/commit--entities graph (list (list ticket fields readers)))
                       (verify-rows)
                       (check)))
  (list (check)
        (update-ticket (record/with data 'status 'assigned) '(lee sam pat))
        (update-ticket data '(lee sam pat))
        (update-ticket (record/with data 'agent 'pat 'observer 'sam) '(lee sam pat))
        (update-ticket data '(lee pat))
        (update-ticket data '(lee sam pat))
        (update-ticket data '(lee sam pat))))
=> ((((open-count 1)) ((open-count 1)))
    (((open-count 2)) ((open-count 2)))
    (((open-count 1)) ((open-count 1)))
    (((open-count 1)) nil)
    (((open-count 1)) nil)
    (((open-count 1)) ((open-count 1)))
    (((open-count 1)) ((open-count 1))))

; Move the pending ticket, then empty the queue. Neither reader sees
; intermediate states from the two membership writes and the backlink.
(do
  (set other '(local ticket 2)
       moved (record/with (third (rest (first (cwr/latest-entry graph other)))) 'queue '(local queue 2)))
  (cwr/commit--entities graph
    (list '((local queue 1) ((title "Release") (inbox ((local ticket 1)))) (lee sam pat))
          '((local queue 2) ((title "Other") (inbox ((local ticket 2)))) (lee sam))
          (list other moved '(lee sam pat))))
  (verify-rows)
  (let after (check)
    (cwr/commit--entities graph '(((local queue 1) ((title "Release") (inbox nil)) (lee sam pat))))
    (verify-rows)
    (list after (check))))
=> ((((open-count 0)) ((open-count 0))) (((open-count 0)) ((open-count 0))))

(do
  (cancel-rows)
  (list (if (contains? deliveries 'patch) t nil)
        (try reason (cwr/apply--query-event snapshot 'patch 99 '(0 nil)) reason 'unexpected)))
=> (t missing-query-base)

; A reader who can follow the link can still lose just the predicate.
; Grant revocation terminates the subscription on an unrelated write.
; Restoration needs a new subscription, with no replay to the old one.
(do
  (set rules (record/with (record/get authored 'read-policy)
               'fields '(((status) (dispatcher agent observer)) ((pending?) (dispatcher observer))))
       restricted (cwp/compile--entity (record/with authored 'read-policy rules) publication allocate)
       instance (cwr/initialize--graph config restricted)
       agent (cwr/open--session instance 'sam)
       events nil
       listen (function ()
                (cwr/subscribe--entity-query agent '(work) count-query '((id 1))
                  (function (status at row) (bel/push (list status at row) events))))
       write (function (who)
               (cwr/commit--entities instance
                 (list (list ticket (record/with data 'observer who) '(lee sam pat))))))
  (cwr/commit--entities instance
    '(((local queue 1) ((title "Release") (inbox ((local ticket 1)))) (lee sam pat))))
  (write 'sam)
  (set stop (listen))
  ; An unrelated write must preserve the subscription's dependency on the ticket.
  (cwr/commit--entities instance '(((local queue 3) ((title "Unrelated") (inbox nil)) (lee))))
  (write 'pat)
  (set hidden (cwr/execute--entity-query agent '(work) count-query '((id 1))))
  (write 'sam)
  (bel/xar instance (record/with (first instance) 'grants nil))
  (cwr/commit--entities instance '(((local queue 2) ((title "Other") (inbox nil)) (lee))))
  (bel/xar instance config)
  (write 'sam)
  (set again (listen))
  (again)
  (write 'pat)
  (list hidden (reverse events)))
=> (nil ((ok 2 ((open-count 0))) (ok 4 nil) (ok 5 ((open-count 0)))
         (unavailable 6 nil) (ok 7 ((open-count 0)))))

; Replace the role check with a posting for each ticket. Revoking
; only the first permit hides the complete count. Editing its sibling
; must not restore a cached partial result. Regrant recomputes both.
(do
  (set permit-pin 'cwp://01940000-0000-7000-8000-000000000008@01940000-0000-7000-8000-000000000018
       rule `((allow (indexed)) (lookup (,permit-pin access self active))
              (fields (((status pending?) (indexed)))) (links ((queue (indexed)))))
       protected (cwp/compile--entity
                   (record/with (record/without authored 'mutations) 'read-policy rule)
                   publication allocate)
       slot `((publisher local) (pin ((type_ref cwp://01940000-0000-7000-8000-000000000008)
                                     (definition_ref ,permit-pin))))
       permits (cwp/compile--entity
                 `((name ~permit) (fields ((subject (ref ~ticket)) (reader (ref ~coworker)) (state symbol)))
                   (indexes ((access ((keys (subject reader state))))))
                   (read-policy ((allow (indexed)) (lookup (,permit-pin access self active)))))
                 (record/create 'types (record/with (record/get protected 'types) 'permit slot))
                 allocate protected)
       current (cwr/initialize--graph config permits)
       reader (cwr/open--session current 'sam)
       events nil)
  (cwr/commit--entities current
    '(((local queue 1) ((title "Queue") (inbox ((local ticket 1) (local ticket 2)))) (lee sam))
      ((local ticket 1) ((queue (local queue 1)) (dispatcher lee) (status ready)) (lee sam))
      ((local ticket 2) ((queue (local queue 1)) (dispatcher lee) (status ready)) (lee sam))
      ((local permit 1) ((subject (local ticket 1)) (reader sam) (state active)) (lee))
      ((local permit 2) ((subject (local ticket 2)) (reader sam) (state active)) (lee))))
  (set stop (cwr/subscribe--entity-query reader '(work) count-query '((id 1))
              (function (status at value) (bel/push value events))))
  (list (try reason (cwr/grade--resource reader ticket 1 "private") reason 'unexpected)
        (try reason (cwr/list--grades reader ticket) reason 'unexpected)
        events))
=> (resource-unavailable resource-unavailable (((open-count 2))))

(do
  (define-function permit (state)
    (cwr/commit--entities current
      `(((local permit 1) ((subject (local ticket 1)) (reader sam) (state ,state)) (lee)))))
  (permit 'revoked)
  (set cleared (first events))
  (cwr/commit--entities current
    '(((local ticket 2) ((queue (local queue 1)) (dispatcher lee) (status done)) (lee sam))))
  (set hidden (cwr/execute--entity-query reader '(work) count-query '((id 1))))
  (permit 'active)
  (stop)
  (list cleared hidden (reverse events)))
=> (nil nil (((open-count 2)) nil ((open-count 1))))
```
