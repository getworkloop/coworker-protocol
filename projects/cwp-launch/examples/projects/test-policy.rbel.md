# Assign and finish shared work

Run `coworkers/bin/rbel test --dir projects/cwp-launch/examples/projects`.
The host seeds a shared backlog. All three coworkers have both action
capabilities. Pat is a reviewer on one task and cannot see the other.

```rbel example=planning-policy
(do
  (require "team.rbel.md")
  (require "~@/areas/cwr/entity-query.rbel.md")
  (set graph (team/create--graph 'alpha t t)
       lee (cwr/open--session graph 'lee) sam (cwr/open--session graph 'sam)
       pat (cwr/open--session graph 'pat)
       manager '(inspect edit manage) worker '(see work) reviewer '(review)
       project '(alpha project 1) task '(alpha task 9) hidden '(alpha task 2))
  (cwr/commit--entities graph (team/shared--rows)))
=> 1

(do
  (set review (cwr/open--entity-index pat reviewer) before (cwr/get--graph-state graph))
  (list (review 'read hidden) (review 'outgoing project 'tracks) (review 'incoming task 'tracks)
        (record/get (review 'read task) 'data) (cwr/read--resource pat task)
        (record/get (cwr/read--resource pat project) 'backlog)
        (try reason (cwr/read--resource pat hidden) reason 'unexpected)))
=> (nil nil nil ((status ready) (assignee lee) (reviewer pat)) ((status ready) (assignee lee) (reviewer pat)) nil resource-unavailable)

(do
  (define-function attempt (who ref action input grants)
    (try reason (cwr/mutate--entity who ref action input grants) reason 'unexpected))
  (define-function raw (batch)
    (try reason (cwr/write--entities pat batch reviewer) reason 'unexpected))
  (list (attempt pat task 'assign '((to pat)) reviewer)
        (attempt pat task 'complete nil reviewer)
        (attempt lee task 'assign '((to sam)) '(inspect edit))
        (attempt lee task 'assign '((to sam) (actor lee)) manager)
        (attempt lee task 'assign '((to stranger)) manager)
        (attempt lee task 'complete nil manager)
        (attempt sam '(alpha task 8) 'draft '((summary "Fake")) worker)
        (attempt lee '(beta task 9) 'assign '((to sam)) manager)
        (raw '(((alpha task 8) nil (pat))))
        (raw '(((alpha task 9) ((project_ref (alpha project 2))) (pat))))
        (raw '(((alpha project 1) ((name "Release") (backlog nil)) (pat))))
        (identical? before (cwr/get--graph-state graph))))
=> (permission-denied permission-denied permission-denied invalid-action-input invalid-action-input invalid-transition permission-denied permission-denied permission-denied permission-denied permission-denied t)

(do
  (set call (cwr/mutate--entity lee task 'assign '((to sam)) manager)
       view (cwr/open--entity-index sam worker))
  (list (record/get (cwr/read--resource lee (cwr/await--outcome lee call)) 'result)
        (view 'latest project 'tracks 1) (view 'incoming task 'tracks)
        (record/get (view 'read task) 'data)
        (try reason (review 'read task) reason 'unexpected)))
=> (((entity_ref (alpha task 9))) ((alpha task 9)) (alpha project 1) ((summary "Build") (status assigned) (assignee sam) (reviewer pat)) stale-entity-index)

(do
  (set assigned (cwr/get--graph-state graph))
  (list (attempt pat task 'complete nil reviewer)
        (attempt lee task 'complete nil manager)
        (attempt lee task 'assign '((to lee)) manager)
        (identical? assigned (cwr/get--graph-state graph))))
=> (permission-denied permission-denied invalid-transition t)

(do
  (cwr/mutate--entity sam task 'complete nil worker)
  (set completed (cwr/get--graph-state graph))
  (list (record/get (cwr/read--resource lee task) 'status)
        (record/get ((cwr/open--entity-index pat reviewer) 'read task) 'data)
        (attempt sam task 'complete nil worker)
        (identical? completed (cwr/get--graph-state graph))))
=> (done ((status done) (assignee sam) (reviewer pat)) invalid-transition t)

(do
  (set query '(entity-query (id integer)
                (cwp://01a2c7e6-dd36-7683-8cbe-73ae9d0f2732@01a2c7f4-af08-7629-a36c-4293c102d737
                 (backlog ordered-many cwp://01a2c7e6-dd36-7683-8cbe-73b431aa634b@01a2c7f4-af08-7629-a36c-4294fbfc816b project_ref
                   (cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73aac37fc5da (status symbol) (summary text) (manager symbol))))))
  (list (cwr/execute--entity-query sam worker query '((id 1)))
        (cwr/execute--entity-query pat reviewer query '((id 1)))
        (cwr/execute--entity-query pat reviewer
          '(entity-query (id integer)
             (cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73aac37fc5da (summary text) (status symbol)
              (project_ref inverse-one cwp://01a2c7e6-dd36-7683-8cbe-73b431aa634b@01a2c7f4-af08-7629-a36c-4294fbfc816b backlog (cwp://01a2c7e6-dd36-7683-8cbe-73ae9d0f2732@01a2c7f4-af08-7629-a36c-4293c102d737 (name text)))))
          '((id 9)))))
=> (((backlog (((status done) (summary "Build"))))) ((backlog nil)) ((status done)))

(do
  (cwr/mutate--entity lee task 'revoke nil manager)
  (cwr/mutate--entity lee task 'rename '((summary "Private")) manager)
  (list (record/get (cwr/read--resource lee task) 'summary)
        (try reason (cwr/read--resource-version sam task 3 worker) reason 'unexpected)
        ((cwr/open--entity-index sam worker) 'latest project 'tracks 1)
        (attempt sam task 'complete nil worker)))
=> ("Private" resource-unavailable nil permission-denied)

(do
  (set draft '(alpha task 8))
  (cwr/mutate--entity lee draft 'draft '((summary "New")) manager)
  (list (record/get (cwr/read--resource lee draft) 'manager)
        (attempt lee draft 'draft '((summary "Replace")) manager)
        ((cwr/open--entity-index sam worker) 'read draft)))
=> (lee permission-denied nil)

(do
  (cwr/commit--entities graph
    '(((alpha project 1) ((name "Release") (backlog (append-link (alpha task 8)))) (lee sam pat))
      ((alpha task 8) ((summary "New") (status ready) (manager lee) (assignee lee)
                       (reviewer lee) (project_ref (alpha project 1))) (lee))))
  (cwr/mutate--entity lee project 'retitle '((name "Next")) manager)
  (cwr/read--resource lee project))
=> ((name "Next") (backlog ((alpha task 9) (alpha task 2) (alpha task 8))))

(do
  (set active (cwr/open--entity-index lee manager)
       saved (cwr/get--graph-state graph))
  (bel/xar graph (record/with (first graph) 'grants '((inspect lee (read-resource)) (edit lee (write-entities)))))
  (list (try reason (active 'read draft) reason 'unexpected)
        (attempt lee draft 'assign '((to lee)) manager)
        (identical? saved (cwr/get--graph-state graph))))
=> (stale-entity-index permission-denied t)
```

## Reject unsafe declarations

A graph-local declaration cannot install executable effects or treat a
relationship or reader list as a scalar.

```rbel example=planning-policy-schema
(do
  (require "team.rbel.md")
  (set graph (team/create--graph 'beta nil)
       lee (cwr/open--session graph 'lee)
       before (cwr/get--graph-state graph))
  (define-function install (effect)
    (with (schema (team/describe--type 'beta 'item
      '((type_ref cwp://01a2c7e6-dd36-7683-8cbe-7402c52690c1) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-7402c52690c1@01a2c7e6-dd36-7683-8cbe-7403da14b69a)) 'title 'text)
           spec (record/create 'mode 'update 'allow 'readers 'set (list effect))
           policy (record/create 'read 'readers 'mutations (record/create 'rename spec))
           item (record/with (record/get (record/get schema 'types) 'item) 'policy policy))
      (try reason (cwr/define--entities lee (record/with schema 'types (record/create 'item item)) '(define))
           reason 'unexpected)))
  (list (install '(title (eval code))) (install '(readers (constant "pat")))
        (install '(parent (input ref))) (install '(title (constant wrong)))
        (identical? before (cwr/get--graph-state graph))))
=> (invalid-entity-schema invalid-entity-schema invalid-entity-schema invalid-entity-schema t)
```

## A stale writer cannot publish

Two graph instances start from the same checkpoint. The stale writer
still sees a valid transition locally. A failed compare-and-append must
leave its view intact. Reopening recovers the replacement, invocation
and outcome together.

```rbel example=planning-policy-log
(do
  (require "team.rbel.md")
  (require "~@/areas/cwr/entity-index.rbel.md")
  (require "~@/areas/cwr/adapters/graph-log.rbel.md")
  (set entries nil
       log/read (function (cap position)
         (let rows (drop entries position)
           (when rows (list (+ position 1) (first rows)))))
       log/append (function (cap position value)
         (if (= position (length entries))
             (do (set entries (append entries (list value))) (+ position 1))
             'stale)))
  (define-function open-team ()
    (graph-log/open (team/create--graph 'alpha t t) "test" "managed"))
  (set graph (open-team) manager '(inspect edit manage) task '(alpha task 9))
  (cwr/commit--entities graph (team/shared--rows)))
=> 1

(do
  (set stale (open-team) before (cwr/get--graph-state stale)
       other (cwr/open--session stale 'lee) view (cwr/open--entity-index other manager)
       lee (cwr/open--session graph 'lee)
       call (cwr/mutate--entity lee task 'assign '((to sam)) manager))
  (list (try reason (cwr/mutate--entity other task 'assign '((to pat)) manager) reason 'unexpected)
        (identical? before (cwr/get--graph-state stale))
        (record/get (record/get (view 'read task) 'data) 'status)
        (length entries) (length (third (third entries)))))
=> (stale-graph t ready 3 3)

(do
  (set recovered (open-team)
       owner (cwr/open--session recovered 'lee)
       sam (cwr/open--session recovered 'sam))
  (list (record/get (cwr/read--resource owner (cwr/await--outcome owner call)) 'result)
        (record/get ((cwr/open--entity-index sam '(see)) 'read task) 'data)
        (length entries)))
=> (((entity_ref (alpha task 9))) ((summary "Build") (status assigned) (assignee sam) (reviewer pat)) 3)

(do
  (set project '(alpha project 1))
  (cwr/commit--entities recovered
    '(((alpha project 1) ((name "Release") (backlog (append-link (alpha task 8)))) (lee sam pat))
      ((alpha task 8) ((summary "New") (status ready) (manager lee) (assignee lee)
                       (reviewer lee) (project_ref (alpha project 1))) (lee))))
  (set pin (record/get ((cwr/open--entity-index owner manager) 'read project) 'definition_ref))
  (cwr/mutate--entity owner project 'retitle '((name "Next")) manager)
  (define-function ordered (reader)
    (let view (cwr/open--entity-index reader manager)
      (list (= pin (record/get (view 'read project) 'definition_ref))
            (record/get (cwr/read--resource reader project) 'backlog)
            (view 'outgoing project 'tracks))))
  (set current (ordered owner))
  (list current (= current (ordered (cwr/open--session (open-team) 'lee)))))
=> ((t ((alpha task 9) (alpha task 2) (alpha task 8)) ((alpha task 9) (alpha task 2) (alpha task 8))) t)
```
