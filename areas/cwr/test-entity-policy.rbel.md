# Authorize a linked creation

A queue accepts tickets from Lee. Pat can review a ticket and Sam can
close one after assignment. Neither has a reader entry on a ticket
before the operation that gives them a role. The internal note and
watcher relationship have no read rule. The queue counts open and
assigned tickets only for readers who may inspect every linked ticket.
The publisher uses a fixed pool of UUIDs so replay can check the original
relationship after a new ticket definition replaces it.

```rbel example=authored-policy
(do
  (require "~@/areas/cwp/compile-entity.rbel.md")
  (require "live-query.rbel.md")
  (set publication
    '((types
       ((ticket ((publisher help) (pin ((type_ref cwp://01940000-0000-7000-8000-000000000001)
                  (definition_ref cwp://01940000-0000-7000-8000-000000000001@01940000-0000-7000-8000-000000000011)))))
        (queue ((publisher help) (pin ((type_ref cwp://01940000-0000-7000-8000-000000000002)
                 (definition_ref cwp://01940000-0000-7000-8000-000000000002@01940000-0000-7000-8000-000000000012)))
                (fields ((title text)))
                (derived ((remaining-count ((type integer)
                                            (value (count (filter tickets pending?)))))))))
        (person ((publisher help) (pin ((type_ref cwp://01940000-0000-7000-8000-000000000003)
                  (definition_ref cwp://01940000-0000-7000-8000-000000000003@01940000-0000-7000-8000-000000000013)))
                 (participant t) (fields nil)))))
      (relationships nil))
    ids '((queue ((logical "01940000-0000-7000-8000-000000000004")
                  (revision "01940000-0000-7000-8000-000000000014")))
          (owner ((logical "01940000-0000-7000-8000-000000000005")
                  (revision "01940000-0000-7000-8000-000000000015")))
          (worker ((logical "01940000-0000-7000-8000-000000000006")
                   (revision "01940000-0000-7000-8000-000000000016")))
          (watcher ((logical "01940000-0000-7000-8000-000000000007")
                    (revision "01940000-0000-7000-8000-000000000017"))))
    allocate (function (owner key purpose) (record/get (record/get ids key) purpose))
    ticket-type
    '((name ~ticket)
      (fields ((note text) (state (enum open taken closed))))
      (relationships ((queue (one ~queue) (inverse (ordered-many tickets)))
                      (owner (one ~person)) (worker (optional-one ~person))
                      (watcher (optional-one ~person))))
      (derived ((pending? ((type boolean) (value (!= state (constant closed)))))))
      (read-policy ((allow (owner worker watcher))
                    (fields (((state pending?) (owner worker watcher))))
                    (links ((queue (owner worker)) (owner (owner worker)) (worker (owner worker))))))
      (mutations
       ((file ((mode create) (input ((queue (ref ~queue)) (watcher (optional (ref ~person)))))
               (allow (can-append? actor (input queue) tickets))
               (set ((note (constant "Internal")) (state (constant open))))
               (link ((owner actor) (watcher (input watcher)) (queue (input queue))))))
        (route ((mode update) (allow owner) (input ((to (ref ~person))))
                (require (and (= state (constant open)) (participant? (input to))))
                (set ((state (constant taken))))
                (link ((worker (input to))))))
        (close ((mode update) (allow worker) (require (= state (constant taken)))
                (set ((state (constant closed))))))
        (replace ((mode update) (allow owner) (input ((to (ref ~person))))
                  (link ((worker (input to)))))))))
    schema (cwp/compile--entity ticket-type publication allocate)
    config '((ref help) (runtime_ref here) (bindings ((lee app) (sam app) (pat app)))
        (grants ((edit lee (read-resource write-entities file route replace define-entities))
                 (add lee (append-tickets)) (work sam (read-resource write-entities close))
                 (review pat (read-resource write-entities close)))))
    graph (cwr/initialize--graph config schema)
    lee (cwr/open--session graph 'lee) sam (cwr/open--session graph 'sam)
    pat (cwr/open--session graph 'pat) queue '(help queue 1) ticket '(help ticket 2)
    args (record/create 'queue queue 'watcher 'pat))
  (cwr/write--entities lee '(((help queue 1) ((title "Requests") (tickets nil)) (lee sam pat))) '(edit)))
=> 1

(do
  (list (get 'remaining-count (cwr/read--resource pat queue))
        (try reason
          (cwr/write--entities lee
            '(((help queue 1) ((title "Fake") (remaining-count 9)) (lee))) '(edit))
          reason 'unexpected)))
=> ((remaining-count 0) permission-denied)

(do
  (set changes (record/get ticket-type 'mutations)
       route (record/get changes 'route)
       spoof (record/with route 'set '((worker (input to))))
       invalid (record/with ticket-type 'mutations (record/with changes 'route spoof)))
  (list (try reason (cwp/compile--entity invalid publication allocate) reason 'unexpected)
        (try reason (cwp/compile--entity
                      (record/with ticket-type 'read-policy '((allow (note)))) publication allocate)
             reason 'unexpected)))
=> (invalid-entity-policy invalid-entity-policy)

(do
  (set before (cwr/get--graph-state graph))
  (list (try reason (cwr/mutate--entity lee ticket 'file args '(edit)) reason 'unexpected)
        (try reason (cwr/mutate--entity lee ticket 'file (record/with args 'actor 'pat) '(edit add)) reason 'unexpected)
        (try reason (cwr/mutate--entity lee ticket 'file (record/with args 'owner 'pat) '(edit add)) reason 'unexpected)
        (try reason (cwr/write--entities lee (list (list ticket nil '(lee))) '(edit)) reason 'unexpected)
        (identical? before (cwr/get--graph-state graph))))
=> (permission-denied invalid-action-input invalid-action-input permission-denied t)

(do
  (cwr/mutate--entity lee ticket 'file args '(edit add))
  (set view (cwr/open--entity-index pat '(review)))
  (list (first (cwr/get--graph-state graph)) (cwr/read--resource pat ticket)
        (view 'incoming ticket 'queue) (view 'outgoing queue 'queue)
        (record/get (cwr/read--resource lee queue) 'tickets)
        (try reason
          (cwr/write--entities lee '(((help queue 1) ((title "Clear") (tickets nil)) (lee))) '(edit))
          reason 'unexpected)
        (get 'note (cwr/read--resource lee ticket))
        ((cwr/open--entity-index sam '(work)) 'read ticket)))
=> (2 ((state open) (pending? t)) nil nil ((help ticket 2)) permission-denied nil nil)

(do
  (set pin (cwp/revision-ref (record/get (record/get schema 'types) 'ticket))
       person (cwp/revision-ref (record/get (record/get schema 'types) 'person))
       selection (list 'entity-query '(id integer)
                   (list pin (list 'worker (list 'optional-one person))
                         '(state (enum open taken closed))))
       task-id '((id 2)) events nil)
  (define-function selected (session grants)
    (cwr/execute--entity-query session grants selection task-id))
  (set cancel (cwr/subscribe--entity-query sam '(work) selection task-id
                (function (status checkpoint value)
                  (bel/push (list status checkpoint value) events))))
  (list (selected lee '(edit)) (selected pat '(review))
        (get 'worker (cwr/read--resource lee ticket))
        (get 'worker (cwr/read--resource pat ticket))))
=> (((worker nil) (state open)) ((state open)) (worker nil) nil)

(do
  (set original (cwr/get--graph-state graph))
  (list (try reason (cwr/mutate--entity lee ticket 'route '((to unknown)) '(edit)) reason 'unexpected)
        (try reason (cwr/mutate--entity lee ticket 'route '((to sam)) '(work)) reason 'unexpected)
        (identical? original (cwr/get--graph-state graph))))
=> (invalid-entity-reference permission-denied t)

(do
  (cwr/mutate--entity lee ticket 'route '((to sam)) '(edit))
  (set count-query (list 'entity-query '(id integer)
                     (list (cwp/revision-ref (record/get (record/get schema 'types) 'queue))
                           '(remaining-count integer)))
       counts nil
       stop-count (cwr/subscribe--entity-query lee '(edit) count-query '((id 1))
                    (function (status at value) (bel/push (list status at value) counts)))
       assigned (cwr/get--graph-state graph) notifications events)
  (list (selected lee '(edit)) (selected pat '(review))
        (try reason (cwr/mutate--entity pat ticket 'close nil '(review)) reason 'unexpected)
        (identical? assigned (cwr/get--graph-state graph)) (identical? notifications events)
        (try reason (cwr/read--resource-version sam ticket 2 '(work)) reason 'unexpected)
        (reverse events)))
=> (((worker sam) (state taken)) ((state taken)) permission-denied t t resource-unavailable
    ((ok 2 nil) (ok 3 ((worker sam) (state taken)))))

(do
  (list counts (get 'remaining-count (cwr/read--resource pat queue))))
=> (((ok 3 ((remaining-count 1)))) nil)

(do
  (cwr/mutate--entity sam ticket 'close nil '(work))
  (stop-count)
  (reverse counts))
=> ((ok 3 ((remaining-count 1))) (ok 4 ((remaining-count 0))))

(do
  (list (get 'remaining-count (record/get (cwr/read--resource-version lee queue 3 '(edit)) 'data))
        (get 'remaining-count (cwr/read--resource lee queue))))
=> ((remaining-count 1) (remaining-count 0))

(do
  (cwr/mutate--entity lee ticket 'replace '((to lee)) '(edit))
  (cancel)
  (list (try reason (cwr/read--resource-version sam ticket 3 '(work)) reason 'unexpected)
        (selected sam '(work)) (take events 2)))
=> (resource-unavailable nil ((ok 5 nil) (ok 4 ((worker sam) (state closed)))))

(do
  (cwr/mutate--entity lee '(help ticket 3) 'file (record/create 'queue queue) '(edit add))
  (list (get 'watcher (cwr/read--resource lee '(help ticket 3)))
        (record/get (cwr/read--resource lee queue) 'tickets)
        ((cwr/open--entity-index pat '(review)) 'read '(help ticket 3))))
=> (nil ((help ticket 2) (help ticket 3)) nil)

(do
  (set inbox '(help queue "01940000-0000-7000-8000-000000000032")
       item '(help ticket "01940000-0000-7000-8000-000000000031")
       created 'cwp://01940000-0000-7000-8000-000000000031@01940000-0000-7000-8000-000000000041
       appended 'cwp://01940000-0000-7000-8000-000000000032@01940000-0000-7000-8000-000000000042
       routed 'cwp://01940000-0000-7000-8000-000000000031@01940000-0000-7000-8000-000000000043
       filing (record/create 'queue inbox 'watcher 'pat))
  (cwr/write--entity-revisions lee
    '((cwp://01940000-0000-7000-8000-000000000032@01940000-0000-7000-8000-000000000040
       cwp://01940000-0000-7000-8000-000000000002@01940000-0000-7000-8000-000000000012
       ((title "Inbox") (tickets nil)) (lee sam pat))) '(edit))
  (set prior (cwr/get--graph-state graph))
  (list (try reason (cwr/mutate--entity lee item 'file filing '(edit add) created) reason 'unexpected)
        (identical? prior (cwr/get--graph-state graph))))
=> (revision-required t)

(do
  (cwr/mutate--entity lee item 'file filing '(edit add) created appended)
  (cwr/mutate--entity lee item 'route '((to sam)) '(edit) routed)
  (set state (cwr/get--graph-state graph)
       fresh (cwr/initialize--graph config schema)
       rebuilt (cwr/index--changes 'help (cwr/get--graph-state fresh)
                 (take state 3) (record/get config 'bindings)))
  (bel/xar (second fresh) rebuilt)
  (set manager (cwr/open--session fresh 'lee) worker (cwr/open--session fresh 'sam))
  (list (record/get (cwr/read--entity-path manager created '(edit)) 'checkpoint_ref)
        (record/get (cwr/read--entity-path manager appended '(edit)) 'checkpoint_ref)
        (cwr/read--entity-path manager
          'cwp://01940000-0000-7000-8000-000000000031@01940000-0000-7000-8000-000000000041/queue/title '(edit))
        (try reason (cwr/read--entity-path worker created '(work)) reason 'unexpected)
        (record/get (record/get (cwr/read--entity-path worker routed '(work)) 'data) 'state)))
=> (8 8 "Inbox" resource-unavailable taken)

(do
  (set owner-type (record/get (record/get schema 'types) 'ticket)
       queue-id (cwp/revision-ref (cwp/published-relationship owner-type 'queue))
       worker-id (cwp/revision-ref (cwp/published-relationship owner-type 'worker))
       plan (cwr/entity-plan rebuilt))
  (list (cwr/pinned-link plan worker-id)
        ((cwr/open--entity-index manager '(edit)) 'incoming item queue-id)
        (try reason ((cwr/open--entity-index manager '(edit)) 'incoming item worker-id)
             reason 'unexpected)))
=> (nil (help queue "01940000-0000-7000-8000-000000000032") unknown-relationship)

(do
  (set reviewer (cwr/open--session fresh 'pat)
       old-worker 'cwp://01940000-0000-7000-8000-000000000031@01940000-0000-7000-8000-000000000041/worker
       now-worker 'cwp://01940000-0000-7000-8000-000000000031/worker)
  (list (cwr/read--entity-path manager old-worker '(edit))
        (cwr/read--entity-path manager now-worker '(edit))
        (try reason (cwr/read--entity-path reviewer old-worker '(review)) reason 'unexpected)
        (try reason (cwr/read--entity-path reviewer now-worker '(review)) reason 'unexpected)))
=> (nil sam resource-unavailable resource-unavailable)

(do
  (set later-pin '((type_ref cwp://01940000-0000-7000-8000-000000000001)
                   (definition_ref cwp://01940000-0000-7000-8000-000000000001@01940000-0000-7000-8000-000000000021))
       next-ids '((queue "01940000-0000-7000-8000-000000000024")
                  (owner "01940000-0000-7000-8000-000000000025")
                  (worker "01940000-0000-7000-8000-000000000026")
                  (watcher "01940000-0000-7000-8000-000000000027"))
       replacements (record/create 'ticket pin)
       later (cwp/compile--entity ticket-type
               (record/with publication 'replaces replacements
                 'types (record/with (record/get publication 'types) 'ticket
                          (record/create 'publisher 'help 'pin later-pin)))
               (function (owner key purpose)
                 (if (= purpose 'revision) (record/get next-ids key)
                     (error 'unexpected-allocation)))
               schema)
       current-id (cwp/revision-ref
                    (cwp/published-relationship (record/get (record/get later 'types) 'ticket) 'queue)))
  (cwr/define--entities manager (record/with later 'replaces replacements) '(edit))
  (set upgraded-view (cwr/open--entity-index manager '(edit)))
  (list (= current-id queue-id)
        (= inbox (upgraded-view 'incoming item queue-id))
        (= inbox (upgraded-view 'incoming item 'queue))
        (upgraded-view 'incoming item current-id)
        (= (list item) (upgraded-view 'outgoing inbox 'queue))
        (upgraded-view 'outgoing inbox current-id)
        (cwr/read--entity-path manager
          'cwp://01940000-0000-7000-8000-000000000031@01940000-0000-7000-8000-000000000041/queue/title '(edit))))
=> (nil t t nil t nil "Inbox")

(do
  (cwr/write--entity-revisions manager
    '((cwp://01940000-0000-7000-8000-000000000032@01940000-0000-7000-8000-000000000044
       cwp://01940000-0000-7000-8000-000000000002@01940000-0000-7000-8000-000000000012
       ((title "Private") (tickets (cwp://01940000-0000-7000-8000-000000000031))) (sam))) '(edit))
  (list (try reason (cwr/read--entity-path manager
          'cwp://01940000-0000-7000-8000-000000000031@01940000-0000-7000-8000-000000000041/queue/title '(edit))
          reason 'unexpected)
        (cwr/read--entity-path worker 'cwp://01940000-0000-7000-8000-000000000031/queue/title '(work))))
=> (resource-unavailable "Private")

(do
  (bel/xar fresh (record/with config 'grants '((work pat (read-resource write-entities close)))))
  (list (try reason (cwr/read--entity-path worker routed '(work)) reason 'unexpected)
        (try reason (cwr/mutate--entity worker item 'close nil '(work)) reason 'unexpected)))
=> (permission-denied permission-denied)

(do
  (bel/xar fresh (record/with config 'bindings '((lee app) (pat app))))
  (list (try reason (cwr/read--entity-path worker routed '(work)) reason 'unexpected)
        ((cwr/open--entity-index worker '(work)) 'read item)
        (try reason (cwr/mutate--entity worker item 'close nil '(work)) reason 'unexpected)))
=> (resource-unavailable nil permission-denied)

(do
  (cwr/mutate--entity lee '(help ticket 3) 'route '((to sam)) '(edit))
  (list (record/get (cwr/read--resource sam queue) 'tickets)
        (get 'remaining-count (cwr/read--resource sam queue))
        (get 'remaining-count (cwr/read--resource lee queue))
        (cwr/execute--entity-query sam '(work) count-query '((id 1)))))
=> (((help ticket 3)) nil (remaining-count 1) nil)

; Sam can only see ticket 3. Sam routes the new ticket to Lee, who checks
; the complete order both before and after rebuilding the indexes.
(do
  (set filing-config (record/with config 'grants
                       (prepend (record/get config 'grants) '(submit sam (file append-tickets route)))))
  (bel/xar graph filing-config)
  (define-function orders (instance)
    (map '(sam lee)
      (function (actor)
        (record/get (cwr/read--resource (cwr/open--session instance actor) queue) 'tickets))))
  (set before-append (orders graph))
  (cwr/mutate--entity sam '(help ticket 4) 'file
    (record/create 'queue queue) '(work submit))
  (cwr/mutate--entity sam '(help ticket 4) 'route '((to lee)) '(work submit))
  (set replay (cwr/initialize--graph filing-config schema))
  (bel/xar (second replay)
    (cwr/index--changes 'help (cwr/get--graph-state replay)
      (take (cwr/get--graph-state graph) 3) (record/get filing-config 'bindings)))
  (list before-append (orders graph) (= (orders graph) (orders replay))))
=> ((((help ticket 3)) ((help ticket 2) (help ticket 3)))
    (((help ticket 3) (help ticket 4)) ((help ticket 2) (help ticket 3) (help ticket 4)))
    t)
```
