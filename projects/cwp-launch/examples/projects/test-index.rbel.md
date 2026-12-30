# Planning in two graphs

Run the examples from the repository root.

```sh
coworkers/bin/rbel test --dir projects/cwp-launch/examples/projects
```

## The team installs planning in alpha

Both [teams](team.rbel.md) give Lee the same grants. Alpha includes
the [planning pack](pack.rbel.md). Beta has no definition for a project
or a task, even after Lee writes both kinds in alpha. Appending the
third task shares the first task’s index entry with the previous
checkpoint. Reordering the backlog later puts a hidden task between
two visible tasks. Sam’s page still fills both slots.

```rbel example=planning-index
(do
  (require "team.rbel.md")
  (require "~@/areas/cwr/entity-index.rbel.md")
  (set alpha (team/create--graph 'alpha t)
       beta (team/create--graph 'beta nil)
       lee (cwr/open--session alpha 'lee)
       sam (cwr/open--session alpha 'sam)
       other (cwr/open--session beta 'lee)
       project '(alpha project 1)
       first-task '(alpha task 9)
       next-task '(alpha task 2))
  (cwr/write--entities lee
    '(((alpha project 1) ((name "Release") (backlog ((alpha task 9) (alpha task 2)))) (lee sam))
      ((alpha task 9) ((summary "Build") (status ready) (project_ref (alpha project 1))) (lee sam))
      ((alpha task 2) ((summary "Test") (status waiting) (project_ref (alpha project 1))) (lee sam)))
    '(edit)))
=> 1

(try reason
  (cwr/write--entities other '(((beta project 1) ((name "Release") (backlog nil)) (lee))) '(edit))
  reason 'unexpected)
=> unknown-entity-type

(try reason
  (cwr/write--entities other
    '(((beta task 9) ((summary "Build") (status ready) (project_ref (beta project 1))) (lee)))
    '(edit))
  reason 'unexpected)
=> unknown-entity-type

(record/get (cwr/read--resource-version other 'lee 'latest '(inspect)) 'checkpoint_ref)
=> 0

(do
  (set initial (cwr/open--entity-index sam '(see))
       untouched (cwr/latest-entry alpha first-task)
       original (initial 'read first-task))
  (list (initial 'outgoing project 'tracks) (initial 'incoming next-task 'tracks)
        (record/get original 'data)))
=> (((alpha task 9) (alpha task 2)) (alpha project 1) ((summary "Build") (status ready)))

(cwr/write--entities lee
  '(((alpha project 1) ((name "Release") (backlog (append-link (alpha task 5)))) (lee sam))
    ((alpha task 5) ((summary "Ship") (status waiting) (project_ref (alpha project 1))) (lee sam)))
  '(edit))
=> 2

(do (set current (cwr/open--entity-index lee '(inspect)))
    (list (current 'latest project 'tracks 2)
          (record/get (current 'read first-task) 'version_ref)
          (identical? untouched (cwr/latest-entry alpha first-task))))
=> (((alpha task 2) (alpha task 5)) 1 t)

(cwr/write--entities lee
  '(((alpha task 9) ((summary "Build") (status done) (project_ref (alpha project 1))) (lee)))
  '(edit))
=> 3

(try reason (initial 'read first-task) reason 'unexpected)
=> stale-entity-index

(do (set limited (cwr/open--entity-index sam '(see))
         full (cwr/open--entity-index lee '(inspect)))
    (list (limited 'read first-task) (limited 'incoming first-task 'tracks)
          (limited 'outgoing project 'tracks) (full 'outgoing project 'tracks)))
=> (nil nil ((alpha task 2) (alpha task 5)) ((alpha task 9) (alpha task 2) (alpha task 5)))

(list (record/get original 'checkpoint_ref) (record/get original 'data)
      (record/get (full 'read first-task) 'data)
      (record/get (record/get (cwr/read--resource-version lee first-task 1 '(inspect)) 'data) 'status))
=> (1 ((summary "Build") (status ready)) ((summary "Build") (status done)) ready)

(cwr/write--entities lee
  '(((alpha project 1) ((name "Release") (backlog ((alpha task 5) (alpha task 9) (alpha task 2)))) (lee sam)))
  '(edit))
=> 4

(do (set page (cwr/open--entity-index sam '(see)))
    (list (page 'latest project 'tracks 0) (page 'latest project 'tracks 1)
          (page 'latest project 'tracks 2) (page 'incoming next-task 'tracks)))
=> (nil ((alpha task 2)) ((alpha task 5) (alpha task 2)) (alpha project 1))

(record/get (record/get (cwr/read--resource-version lee project 2 '(inspect)) 'data) 'backlog)
=> ((alpha task 9) (alpha task 2) (alpha task 5))
```

## Lee adds a type to a running graph

The [replay check](replay.rbel.md) exercises the same declaration across
two independent log host processes.

Sam cannot use Lee’s grant. Lee can add a checklist and write it through
the same session. A second definition changes the field kind and fails.
The view opened before that attempt still reads the same version.

```rbel example=planning-local-type
(do
  (require "team.rbel.md")
  (require "~@/areas/cwr/entity-index.rbel.md")
  (set graph (team/create--graph 'alpha t)
       lee (cwr/open--session graph 'lee)
       sam (cwr/open--session graph 'sam)
       other (cwr/open--session (team/create--graph 'beta t) 'lee)
       schema (team/describe--type 'alpha 'checklist
      '((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73d203277c97) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73d203277c97@01a2c7e6-dd36-7683-8cbe-73d396dd449a)) 'label 'text)
       item '(alpha checklist 1))
  (try reason (cwr/define--entities sam schema '(define)) reason 'unexpected))
=> permission-denied

(record/get (cwr/read--resource-version lee 'lee 'latest '(inspect)) 'checkpoint_ref)
=> 0

(try reason
  (cwr/write--entities lee '(((alpha checklist 1) ((label "Review")) (lee))) '(edit))
  reason 'unexpected)
=> unknown-entity-type

(cwr/define--entities lee schema '(define))
=> 1

(cwr/write--entities lee '(((alpha checklist 1) ((label "Review")) (lee))) '(edit))
=> 2

(do (set view (cwr/open--entity-index lee '(inspect)))
    (view 'read item))
=> ((checkpoint_ref 2) (version_ref 2) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73d203277c97@01a2c7e6-dd36-7683-8cbe-73d396dd449a) (data ((label "Review"))))

(try reason
  (cwr/define--entities lee (team/describe--type 'alpha 'checklist
      '((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73d203277c97) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73d203277c97@01a2c7e6-dd36-7683-8cbe-73d396dd449a)) 'label 'symbol) '(define))
  reason 'unexpected)
=> conflicting-entity-definition

(try reason
  (cwr/define--entities lee (team/describe--type 'alpha 'project
      '((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73d8e2040f01) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73d8e2040f01@01a2c7e6-dd36-7683-8cbe-73d9c71c0adc)) 'name 'symbol) '(define))
  reason 'unexpected)
=> conflicting-entity-definition

(try reason
  (cwr/write--entities sam '(((alpha checklist 1) ((label "Changed")) (sam))) '(edit))
  reason 'unexpected)
=> permission-denied

(view 'read item)
=> ((checkpoint_ref 2) (version_ref 2) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73d203277c97@01a2c7e6-dd36-7683-8cbe-73d396dd449a) (data ((label "Review"))))

(try reason
  (cwr/write--entities other '(((beta checklist 1) ((label "Review")) (lee))) '(edit))
  reason 'unexpected)
=> unknown-entity-type

(record/get (cwr/read--resource-version other 'lee 'latest '(inspect)) 'checkpoint_ref)
=> 0
```

## Indexed operations skip the history search

This isolated example replaces `find` with a guard that rejects a
search of the graph’s version list. A historical read serves as the
positive control. An append, a current read, a miss and both directions
of the relationship must work with the guard in place.

```rbel example=planning-history
(do
  (require "team.rbel.md")
  (require "~@/areas/cwr/entity-index.rbel.md")
  (set graph (team/create--graph 'alpha t)
       lee (cwr/open--session graph 'lee)
       project '(alpha project 1)
       task '(alpha task 4))
  (cwr/write--entities lee
    '(((alpha project 1) ((name "Release") (backlog nil)) (lee))) '(edit))
  (set history (second (cwr/get--graph-state graph))
       search find
       find (function (items predicate)
              (if (identical? items history) (error 'history-search)
                  (search items predicate))))
  (cwr/write--entities lee
    '(((alpha project 1) ((name "Release") (backlog (append-link (alpha task 4)))) (lee))
      ((alpha task 4) ((summary "Build") (status ready) (project_ref (alpha project 1))) (lee)))
    '(edit)))
=> 2

(do (set history (second (cwr/get--graph-state graph)))
    (try reason (cwr/read--resource-version lee project 1 '(inspect)) reason 'unexpected))
=> history-search

(with (view (cwr/open--entity-index lee '(inspect))
       result (list (record/get (view 'read task) 'data)
                    (view 'latest project 'tracks 1) (view 'incoming task 'tracks)
                    (view 'read '(alpha task 999))))
  (set find search)
  result)
=> (((summary "Build") (status ready)) ((alpha task 4)) (alpha project 1) nil)
```
