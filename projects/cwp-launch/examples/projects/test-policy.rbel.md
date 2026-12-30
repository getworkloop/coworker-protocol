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
                (cwp://01a2c7e6-dd36-7683-8cbe-73ae9d0f2732@01a2c7e6-dd36-7683-8cbe-73b03cce3c12
                 (backlog ordered-many cwp://01a2c7e6-dd36-7683-8cbe-73b431aa634b@01a2c7e6-dd36-7683-8cbe-73b634905866 project_ref
                   (cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73aac37fc5da (status symbol) (summary text) (manager symbol))))))
  (list (cwr/execute--entity-query sam worker query '((id 1)))
        (cwr/execute--entity-query pat reviewer query '((id 1)))
        (cwr/execute--entity-query pat reviewer
          '(entity-query (id integer)
             (cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73aac37fc5da (summary text) (status symbol)
              (project_ref inverse-one cwp://01a2c7e6-dd36-7683-8cbe-73b431aa634b@01a2c7e6-dd36-7683-8cbe-73b634905866 backlog (cwp://01a2c7e6-dd36-7683-8cbe-73ae9d0f2732@01a2c7e6-dd36-7683-8cbe-73b03cce3c12 (name text)))))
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
