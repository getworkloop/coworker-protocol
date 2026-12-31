# Watch a relationship and a status

Run `coworkers/bin/rbel test --dir areas/cwr live-composite`. The starting
graph uses the session mutation contracts. Pat can see status but cannot
filter by courier. Sam starts with no matches. Replay the committed
rows into an empty tree and inspect the recovered posting. Only one
shipment should be visited despite 16 other assignments. The issuer supplies
fresh UUIDs for this publication. None of the three relationships exposes
an inverse. Verify that moving the courier still updates the private
reverse posting and leaves the recipient posting alone.

A second subscription filters on an unset optional relationship. Lee
must receive the selected pair while Pat must see no match, even
though Pat can see the matching status. After Sam loses the read grant,
Pat completes an unrelated shipment. That commit must terminate Sam’s
subscription. Finally, check that schema installation rejects ambiguous
or unknown index keys.

```rbel example=live-composite
(do
  (require "live-query.rbel.md")
  (require "~@/areas/cwp/compile-entity.rbel.md")
  (set pin 'cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913@01a2c7e6-dd36-7683-8cbe-73fd9a675cc0
       participant
         '((publisher local) (participant t) (fields nil)
           (pin ((type_ref cwp://01940000-0000-7000-8000-000000000003)
                 (definition_ref cwp://01940000-0000-7000-8000-000000000003@01940000-0000-7000-8000-000000000013))))
       person (cwp/revision-ref participant)
       issuer
         '((sender ((logical "01940000-0000-7000-8000-000000000004")
                     (revision "01940000-0000-7000-8000-000000000014")))
           (courier ((logical "01940000-0000-7000-8000-000000000005")
                      (revision "01940000-0000-7000-8000-000000000015")))
           (recipient ((logical "01940000-0000-7000-8000-000000000006")
                      (revision "01940000-0000-7000-8000-000000000016"))))
       metadata
         '((publisher local)
           (pin ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913)
                 (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913@01a2c7e6-dd36-7683-8cbe-73fd9a675cc0))))
       publication (record/create 'types (record/create 'shipment metadata 'coworker participant))
       authored
         '((name ~shipment)
           (fields ((status (enum ready assigned done))))
           (relationships ((sender (one ~coworker)) (courier (optional-one ~coworker))
                           (recipient (optional-one ~coworker))))
           (indexes ((deliveries ((keys (courier status))))))
           (read-policy ((allow (sender courier recipient))
                         (fields (((status) (sender courier recipient))))
                         (links ((sender (sender courier)) (courier (sender courier))
                                 (recipient (sender courier))))))
           (mutations
             ((assign ((mode update) (allow sender)
                       (input ((to (ref ~coworker))))
                       (require (and (= status (constant ready)) (participant? (input to))))
                       (set ((status (constant assigned)))) (link ((courier (input to))))))
              (transfer ((mode update) (allow sender) (input ((to (ref ~coworker))))
                         (set ((status (constant done)))) (link ((courier (input to))))))
              (complete ((mode update) (allow courier) (require (= status (constant assigned)))
                         (set ((status (constant done)))))))))
       config '((ref local) (runtime_ref here) (bindings ((lee app) (sam app) (pat app)))
                (grants ((manage lee (read-resource write-entities assign transfer))
                         (work sam (read-resource write-entities complete))
                         (review pat (read-resource write-entities complete))))
                (resources (((local shipment "01a2c7e6-dd36-7683-8cbe-73fcabc65914")
                             ((sender lee) (recipient pat) (status ready)) (lee pat)))))
       allocate (function (owner key purpose) (record/get (record/get issuer key) purpose))
       schema (cwp/compile--entity authored publication allocate)
       rows (record/get config 'resources) number 17)
  (while (> number 1)
    (bel/push (list (list 'local 'shipment number)
                    '((sender lee) (courier pat) (status assigned)) '(lee sam pat)) rows)
    (set number (- number 1)))
  (set graph (cwr/initialize--graph (record/with config 'resources rows) schema)
       lee (cwr/open--session graph 'lee) sam (cwr/open--session graph 'sam)
       pat (cwr/open--session graph 'pat) shipment '(local shipment "01a2c7e6-dd36-7683-8cbe-73fcabc65914")
       query (list 'entity-query '(where courier status) (list pin '(status (enum ready assigned done))))
       bindings '((courier sam) (status assigned)) events nil reviews nil
       blank (list 'entity-query '(where courier status)
                (list pin (list 'courier (list 'optional-one person))))
       filter-values '((courier nil) (status ready)) unassigned nil hidden nil
       close-empty (cwr/subscribe--entity-query lee '(manage) blank filter-values
                     (function (status checkpoint value) (bel/push value unassigned)))
       close-hidden (cwr/subscribe--entity-query pat '(review) blank filter-values
                      (function (status checkpoint value) (bel/push value hidden)))
       cancel (cwr/subscribe--entity-query sam '(work) query bindings
                (function (status checkpoint value) (bel/push (list status checkpoint value) events)))
       stop (cwr/subscribe--entity-query pat '(review) query bindings
              (function (status checkpoint value) (bel/push value reviews))))
  (list events reviews))
=> (((ok 0 nil)) (nil))

(do
  (cwr/mutate--entity lee shipment 'assign '((to sam)) '(manage))
  (set assigned (cwr/get--graph-state graph))
  (list (reverse events) reviews
        (record/get (cwr/read--resource pat shipment) 'status)
        (cwr/execute--entity-query pat '(review) query bindings)
        (try reason (cwr/mutate--entity pat shipment 'complete nil '(review)) reason 'unexpected)
        (identical? assigned (cwr/get--graph-state graph)) (length events)))
=> (((ok 0 nil) (ok 1 (((status assigned))))) (nil) assigned nil permission-denied t 2)

(list (reverse unassigned) hidden)
=> (((((courier nil))) nil) (nil))

(do
  (define-function replay (snapshot)
    (let initial (list 0 nil nil (cwr/entity-plan snapshot))
      (list config (list (cwr/index--changes 'local initial (take snapshot 3)
                          (record/get config 'bindings))))))
  (set rebuilt (replay assigned) recovered (cwr/open--session rebuilt 'sam))
  (list (cwr/execute--entity-query recovered '(work) query bindings)
        (second (cwr/find--posting (cwr/get--graph-state rebuilt) 'shipment
                  (cwr/posting-path pin 'deliveries '(sam assigned))))
        (try reason
          (cwr/execute--entity-query recovered '(work)
            (list 'entity-query '(where status courier) (third query)) bindings)
          reason 'unexpected)))
=> ((((status assigned))) ((local shipment "01a2c7e6-dd36-7683-8cbe-73fcabc65914")) invalid-entity-query)

(do
  (cwr/mutate--entity sam shipment 'complete nil '(work))
  (set reopened (cwr/open--session (replay (cwr/get--graph-state graph)) 'sam))
  (list (reverse events) reviews (record/get (cwr/read--resource sam shipment) 'status)
        (cwr/execute--entity-query reopened '(work) query bindings)))
=> (((ok 0 nil) (ok 1 (((status assigned)))) (ok 2 nil)) (nil) done nil)

(list (reverse unassigned) hidden)
=> (((((courier nil))) nil) (nil))

(do
  (set direct (list 'entity-query '(id uuid)
                (list pin '(status (enum ready assigned done))
                      (list 'courier (list 'optional-one person))))
       identity-binding (record/create 'id (third shipment)))
  (list (cwr/execute--entity-query sam '(work) direct identity-binding)
        (cwr/execute--entity-query pat '(review) direct identity-binding)
        (try reason (cwr/execute--entity-query sam '(work) direct '((id "invalid")))
             reason 'unexpected)))
=> (((status done) (courier sam)) ((status done)) invalid-entity-query)

(do
  (define-function owners (instance field who)
    (cwr/reverse-posting (cwr/get--graph-state instance) 'shipment pin field who))
  (cwr/mutate--entity lee shipment 'transfer '((to lee)) '(manage))
  (list (= (owners rebuilt 'courier 'sam) (list shipment))
        (= (owners graph 'recipient 'pat) (list shipment))
        (owners graph 'courier 'sam)
        (= (owners graph 'courier 'lee) (list shipment))
        (length events) reviews))
=> (t t nil t 3 (nil))

(do
  (bel/xar graph (record/with (first graph) 'grants
                   '((review pat (read-resource write-entities complete)))))
  (cwr/mutate--entity pat '(local shipment 2) 'complete nil '(review))
  (list (first events) reviews hidden))
=> ((unavailable 4 nil) (nil) (nil))

(do
  (define-function invalid-index? (keys)
    (let invalid (record/with authored 'indexes
                    (record/create 'lookup (record/create 'keys keys)))
      (try reason
        (cwp/compile--entity invalid publication allocate)
        (identical? reason 'invalid-entity-schema) nil)))
  (all? '(nil (unknown) (status status)) invalid-index?))
=> t
```

## Preserve exact targets and ordered posting versions

Two project UUIDs select the same branch. A task moves between them
without changing its assigned-work key. Finishing the middle task
leaves its neighbors in order and the saved checkpoint untouched.

```rbel example=posting-checkpoints
(do
  (require "~@/areas/cwp/memos/task-entity.rbel.md")
  (set graph (planning/create--graph)
       p '(release project "01940000-0000-7000-8000-000000000032")
       q '(release project "01940000-0000-7000-8000-000000000033")
       a '(release task 1) b '(release task 2) c '(release task 3)
       pin (cwp/revision-ref planning/published-task)
       row (function (key data) (list key data '(lee sam pat)))
       data (record/create 'status 'assigned 'summary "Build" 'manager 'lee 'assignee 'sam
                           'reviewer 'pat 'project p)
       moved (record/with data 'project q)
       posting (function (state)
                 (cwr/find--posting state 'task (list pin 'assigned-work '(sam assigned))))
       owners (function (state project)
                (cwr/reverse-posting state 'task pin 'project project)))
  (cwr/commit--entities graph (list (row p '((name "A"))) (row q '((name "B")))))
  (cwr/commit--entities graph (map (list a b c) (function (key) (row key data))))
  (set saved (cwr/get--graph-state graph))
  (cwr/commit--entities graph (list (row b moved)))
  (set changed (cwr/get--graph-state graph))
  (cwr/commit--entities graph (list (row b (record/with moved 'status 'done))))
  (set done (cwr/get--graph-state graph))
  (list (= (owners saved p) (list a b c)) (owners saved q)
        (= (owners changed p) (list a c)) (= (owners changed q) (list b))
        (identical? (first (posting saved)) (first (posting changed)))
        (= (second (posting saved)) (list a b c))
        (= (second (posting done)) (list a c))
        (identical? (first (posting changed)) (first (posting done)))))
=> (t nil t t t t t nil)
```

## Keep component keys distinct

Use the storage boundary to exercise values independently of the
session field validators. Changing an input after insertion must not
rename a posting branch shared with a previous row. Check nil, the
tree sentinel, text, numbers, nested values and partial keys.

```rbel example=posting-components
(do
  (require "~cwr")
  (require "~@/areas/cwp/compile-entity.rbel.md")
  (set pin 'cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913@01a2c7e6-dd36-7683-8cbe-73fd9a675cc0
       metadata '((publisher local)
                  (pin ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913)
                        (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913@01a2c7e6-dd36-7683-8cbe-73fd9a675cc0))))
       publication (record/create 'types (record/create 'task metadata))
       authored '((name ~task) (fields ((assignee text) (status symbol)))
                  (indexes ((assigned-work ((keys (assignee status)))))))
       schema (cwp/compile--entity authored publication nil)
       graph (cwr/initialize--graph '((ref release)) schema)
       lookup-key (function (state values)
                    (second (cwr/find--posting state 'task
                              (cwr/posting-path pin 'assigned-work values))))
       row (function (id values)
             (list (list 'release 'task id)
                   (record/create 'assignee (first values) 'status (second values))
                   '(lee sam pat)))
       mutable (list 'release 'project (append "é🙂" nil)))
  (cwr/commit--entities graph (list (row 1 '((release project "é🙂") ready))))
  (set saved (cwr/get--graph-state graph))
  (cwr/commit--entities graph (list (row 2 (list mutable 'entry))))
  (set changed (cwr/get--graph-state graph))
  (bel/xar (third mutable) \x)
  (list (lookup-key saved '((release project "é🙂") ready))
        (lookup-key changed '((release project "é🙂") ready))
        (lookup-key changed '((release project "é🙂") entry))
        (lookup-key changed (list mutable 'entry))))
=> (((release task 1)) ((release task 1)) ((release task 2)) nil)

(do
  (set tuples '((nil nil) (entry nil) ("entry" nil) ((entry) nil)
                (1 10) (10 1) (1 1) (1 nil) ("1" 1)
                (alpha-123 nil) (beta-123 nil) ("alpha-123" nil))
       id 10)
  (each values tuples
    (cwr/commit--entities graph (list (row id values)))
    (set id (+ id 1)))
  (set state (cwr/get--graph-state graph))
  (list (map tuples (function (values) (third (first (lookup-key state values)))))
        (lookup-key state '(1)) (lookup-key state '(entry))
        (lookup-key state '(entry nil nil))))
=> ((10 11 12 13 14 15 16 17 18 19 20 21) nil nil nil)
```
