# The project a task referred to

Register addressable revisions in the independent planning pack.
The project changes after the task is written. Its earlier name must
remain visible through the task revision while the current task sees
the updated name. Both reads use the same relationship in opposite
directions. Use a fresh graph on replay.

```rbel example=planning-revision-path
(do
  (require "team.rbel.md")
  (require "~@/areas/cwr/entity-index.rbel.md")
  (require "~@/areas/cwr/adapters/graph-log.rbel.md")
  (set entries nil
       log/read (function (cap position)
         (let rows (drop entries position)
           (when rows (list (+ position 1) (first rows)))))
       log/append (function (cap position value)
         (do (set entries (append entries (list value))) (+ position 1))))
  (define-function reopen ()
    (graph-log/open (team/create--graph 'alpha t) "test" "paths"))
  (set graph (reopen) lee (cwr/open--session graph 'lee)
       schema (cwr/compiled--schema (cwr/entity-plan (cwr/get--graph-state graph)))
       project (record/get (cwp/resolve--entity-name schema 'planning '~project) 'definition_ref)
       task (record/get (cwp/resolve--entity-name schema 'planning '~task) 'definition_ref)
       past 'cwp://01a2c7ed-e247-710c-8ddf-f9c805ff3a11@01a2c7ed-e247-710c-8ddf-f9cda1bdbf79/project_ref/name
       current 'cwp://01a2c7ed-e247-710c-8ddf-f9c805ff3a11/project_ref/name)
  (define-function read-as (reader address)
    (cwr/read--entity-path reader address '(see)))
  (define-function project-row (address name readers)
    (list address project (record/create 'name name 'backlog '(cwp://01a2c7ed-e247-710c-8ddf-f9c805ff3a11) 'private "Hidden") readers))
  (define-function task-row (address summary readers)
    (list address task (record/create 'summary summary 'status 'open 'project_ref 'cwp://01a2c7ed-e247-710c-8ddf-f9c7698431ab) readers))
  (cwr/write--entity-revisions lee
    (list (project-row 'cwp://01a2c7ed-e247-710c-8ddf-f9c7698431ab@01a2c7ed-e247-710c-8ddf-f9c923c749c5 "Launch" '(lee sam))
          (task-row 'cwp://01a2c7ed-e247-710c-8ddf-f9c805ff3a11@01a2c7ed-e247-710c-8ddf-f9cda1bdbf79 "Write" '(lee sam))) '(edit)))
=> 1

(do
  (cwr/write--entity-revisions lee
    (list (project-row 'cwp://01a2c7ed-e247-710c-8ddf-f9c7698431ab@01a2c7ed-e247-710c-8ddf-f9ca2fcbf7c8 "Release" '(lee sam))) '(edit))
  (set sam (cwr/open--session graph 'sam))
  (list (read-as sam past) (read-as sam current)
        (read-as sam 'cwp://01a2c7ed-e247-710c-8ddf-f9c7698431ab/backlog/summary)
        (record/get (read-as sam 'cwp://01a2c7ed-e247-710c-8ddf-f9c805ff3a11) 'checkpoint_ref)
        (record/get (read-as sam 'cwp://01a2c7ed-e247-710c-8ddf-f9c805ff3a11@01a2c7ed-e247-710c-8ddf-f9cda1bdbf79) 'checkpoint_ref)))
=> ("Launch" "Release" ("Write") 2 1)

(do
  (define-function denied (address)
    (try reason (read-as sam address) reason 'unexpected))
  (list (denied 'cwp://01a2c7ed-e247-710c-8ddf-f9c7698431ab/private)
        (denied 'cwp://01a2c7ed-e247-710c-8ddf-f9c805ff3a11/project_ref/readers)
        (denied 'cwp://01a2c7ed-e247-710c-8ddf-f9c805ff3a11/summary/secret)
        (denied 'cwp://01a2c7ed-e247-710c-8ddf-f9c805ff3a11@01a2c7ed-e247-710c-8ddf-f9ca2fcbf7c8/project_ref/name)
        (denied 'cwp://01a2c7ed-e247-710c-8ddf-f9c805ff3a11@01a2c7ed-e247-710c-8ddf-f9cf94e88234/summary)
        (denied 'cwp://01a2c7ed-e247-710c-8ddf-f9c7698431ab@01a2c7ed-e247-710c-8ddf-f9c923c749c5/tasks/01a2c7ed-e247-710c-8ddf-f9d00d261e90)
        (denied 'cwp://01a2c7ed-e247-710c-8ddf-f9c805ff3a11//summary)))
=> (unknown-entity-path unknown-entity-path unknown-entity-path resource-unavailable resource-unavailable invalid-entity-ref invalid-entity-ref)

(do
  (cwr/define--entities lee (team/expand--task) '(define))
  (cwr/write--entity-revisions lee (list (task-row 'cwp://01a2c7ed-e247-710c-8ddf-f9c805ff3a11@01a2c7ed-e247-710c-8ddf-f9ce67476bae "Edit" '(lee sam))) '(edit))
  (set recovered (reopen) sam (cwr/open--session recovered 'sam)
       writer (cwr/open--session recovered 'lee))
  (list (read-as sam past) (read-as sam current)
        (read-as sam 'cwp://01a2c7ed-e247-710c-8ddf-f9c7698431ab@01a2c7ed-e247-710c-8ddf-f9c923c749c5/backlog/summary)
        (read-as sam 'cwp://01a2c7ed-e247-710c-8ddf-f9c7698431ab/backlog/summary)
        (= task (record/get (read-as sam 'cwp://01a2c7ed-e247-710c-8ddf-f9c805ff3a11) 'definition_ref))))
=> ("Launch" "Release" ("Write") ("Edit") t)

(list (try reason
        (cwr/write--entity-revisions writer (list (task-row 'cwp://01a2c7ed-e247-710c-8ddf-f9c805ff3a11@01a2c7ed-e247-710c-8ddf-f9cda1bdbf79 "Rewrite" '(lee))) '(edit))
        reason 'unexpected)
      (try reason
        (cwr/write--entity-revisions writer (list (task-row 'cwp://01a2c7ed-e247-710c-8ddf-f9c805ff3a11@01a2c7ed-e247-710c-8ddf-f9ca2fcbf7c8 "Borrow" '(lee))) '(edit))
        reason 'unexpected)
      (read-as sam 'cwp://01a2c7ed-e247-710c-8ddf-f9c805ff3a11/summary))
=> (conflicting-entity-revision conflicting-entity-revision "Edit")

(try reason
  (cwr/write--entity-revisions writer
    (list (project-row 'cwp://01a2c7e6-dd36-7683-8cbe-73ae9d0f2732@01a2c7ed-e247-710c-8ddf-f9cf94e88234 "Collision" '(lee))) '(edit))
  reason 'unexpected)
=> conflicting-entity-revision

(do
  (cwr/write--entity-revisions writer
    (list (project-row 'cwp://01a2c7ed-e247-710c-8ddf-f9c7698431ab@01a2c7ed-e247-710c-8ddf-f9cb3e0629b3 "Secret" '(lee))) '(edit))
  (list (denied past) (denied current) (denied 'cwp://01a2c7ed-e247-710c-8ddf-f9c7698431ab@01a2c7ed-e247-710c-8ddf-f9c923c749c5/name)
        (cwr/read--entity-path writer past '(inspect))))
=> (resource-unavailable resource-unavailable resource-unavailable "Launch")

(do
  (cwr/write--entity-revisions writer
    (list (project-row 'cwp://01a2c7ed-e247-710c-8ddf-f9c7698431ab@01a2c7ed-e247-710c-8ddf-f9cc81969916 "Shared" '(lee sam))) '(edit))
  (list (denied 'cwp://01a2c7ed-e247-710c-8ddf-f9c7698431ab@01a2c7ed-e247-710c-8ddf-f9cb3e0629b3/name) (read-as sam current)))
=> (resource-unavailable "Shared")

(do
  (cwr/write--entity-revisions writer
    (list (list 'cwp://01a2c7ed-e247-710c-8ddf-f9c7698431ab@01a2c7ed-e247-710c-8ddf-f9cf94e88234
                project '((name "Empty") (backlog nil)) '(lee sam))) '(edit))
  (list (denied 'cwp://01a2c7ed-e247-710c-8ddf-f9c7698431ab/backlog/private)
        (read-as sam 'cwp://01a2c7ed-e247-710c-8ddf-f9c7698431ab/backlog/summary)))
=> (unknown-entity-path nil)

(do
  (set entries (list (first entries) (list 'commit 1 (third (third entries)) nil)))
  (try reason (reopen) reason 'unexpected))
=> invalid-graph-commit
```
