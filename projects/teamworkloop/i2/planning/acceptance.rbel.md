# A release across two CWR processes

From the repository root in the development shell, build the pinned compiler
with `projects/teamworkloop/i2/build.sh`, then run
`projects/teamworkloop/i2/planning/acceptance.sh`. The runner checks the
[generated operations](operations.rbel.md) once, then expects `committed`
and `recovered` from separate log hosts sharing one temporary SQLite file.

## Install the planning pack

Start both processes with the same [team](../../../cwp-launch/examples/projects/team.rbel.md).
Only the first process seeds the project. Beta has the same schema and
grants but a separate empty index.

```rbel code
(namespace acceptance)
(require "~@/areas/cwr/adapters/graph-log.rbel.md")
(require "~@/areas/cwr/live-query.rbel.md")
(require "~@/projects/cwp-launch/examples/projects/team.rbel.md")
(require "~@/projects/teamworkloop/i2/planning/operations.rbel.md")

(define-function check (step actual expected)
  (unless (= actual expected) (error step)))

(set existing (log/read "log" 0)
     graph (graph-log/open (team/create--graph 'alpha t t) "log" "managed-release-v1")
     lee (cwr/open--session graph 'lee)
     sam (cwr/open--session graph 'sam)
     pat (cwr/open--session graph 'pat)
     other (cwr/open--session (team/create--graph 'beta t t) 'lee)
     manage '(inspect edit manage) work '(see work) review '(review)
     project '(alpha project 1) task '(alpha task 9)
     events nil
     detail (record/get planning-i2/operations 'lookup_task)
     lookup (record/get planning-i2/operations 'lookup_project)
     assign (record/get planning-i2/operations 'mutate_task_assign)
     complete (record/get planning-i2/operations 'mutate_task_complete))

(define-function read-project (session grants)
  (cwr/execute--entity-query session grants lookup '((id 1))))

(define-function change (session grants operation input)
  (record/get (cwr/execute--entity-mutation session grants operation input) 'result))

(define-function denied (session grants operation input)
  (with (before (cwr/get--graph-state graph) count (length events))
    (check 'write-denied
      (try reason (change session grants operation input) reason 'unexpected)
      'permission-denied)
    (check 'unchanged (identical? before (cwr/get--graph-state graph)) t)
    (check 'quiet (length events) count)))

(check 'isolated (read-project other manage) nil)
```

## Observe the ordered backlog

The first task has the larger key. Lee sees both tasks, Sam sees only
assigned work and Pat cannot follow the link. Keep the complete delivery
history so duplicates, transient leaks and out-of-order updates fail too.

```rbel code
(define-function backlog (owner status)
  (record/create 'backlog
    (list (record/create 'assignee owner 'status status)
          '((assignee lee) (status ready)))))

(define-function mine (status)
  (record/create 'backlog (list (record/create 'assignee 'sam 'status status))))

(set empty '((backlog nil))
     initial (backlog 'lee 'ready)
     assigned (backlog 'sam 'assigned)
     done (backlog 'sam 'done)
     final-view '((backlog (((assignee lee) (status closed)) ((assignee lee) (status assigned)))))
     closed (backlog 'lee 'closed))

(define-function watch (name session grants key (optional query lookup))
  (cwr/subscribe--entity-query session grants query (record/create 'id key)
    (function (status checkpoint value)
      (bel/push (list name status checkpoint value) events))))

(define-function expect (name deliveries)
  (check name
    (map (filter (reverse events) (function (event) (= name (first event)))) rest)
    deliveries))
```

## Assign and complete

Check each delivery before performing any fresh read. Cancel a duplicate
subscription while its next result would still change. A second lookup
on a different project key should never get a second delivery.

```rbel code
(define-function run-release ()
  (check 'empty (read-project lee manage) nil)
  (check 'seed
    (cwr/commit--entities graph
      (append (team/shared--rows) '(((alpha project 2) ((name "Later") (backlog nil)) (lee)))))
    1)
  (watch 'manager lee manage 1)
  (watch 'worker sam work 1)
  (watch 'detail sam work 9 detail)
  (watch 'reviewer pat review 1)
  (watch 'unrelated lee manage 2)
  (watch 'beta other manage 1)
  (let cancel (watch 'cancelled lee manage 1)
    (cancel))
  (expect 'manager (list (list 'ok 1 initial)))
  (expect 'worker (list (list 'ok 1 empty)))
  (denied pat review assign '((id 9) (recipient pat)))
  (check 'assignment (change lee manage assign '((id 9) (recipient sam)))
         '((assignee sam) (manager lee) (status assigned)))
  (expect 'manager (list (list 'ok 1 initial) (list 'ok 2 assigned)))
  (expect 'worker (list (list 'ok 1 empty) (list 'ok 2 (mine 'assigned))))
  (denied lee manage complete '((id 9)))
  (check 'completion (change sam work complete '((id 9)))
         '((assignee sam) (status done)))
  (expect 'manager (list (list 'ok 1 initial) (list 'ok 2 assigned) (list 'ok 3 done)))
  (expect 'worker (list (list 'ok 1 empty) (list 'ok 2 (mine 'assigned))
                        (list 'ok 3 (mine 'done)))))
```

## Withdraw access

Sam loses the task at checkpoint four. Lee edits its private summary
and then assigns the second task to Lee. This changes the selected fields for Lee while Sam must see
nothing new. A denied call must leave both the view and the log alone.

```rbel code
(define-function check-access ()
  (check 'hidden (read-project sam work) empty)
  (check 'review (read-project pat review) empty)
  (check 'revoked (cwr/execute--entity-query sam work detail '((id 9))) nil)
  (check 'history
    (try reason (cwr/read--resource-version sam task 3 work) reason 'unexpected)
    'resource-unavailable)
  (check 'private
    (try reason (cwr/read--resource pat '(alpha task 2)) reason 'unexpected)
    'resource-unavailable)
  (denied sam work complete '((id 9)))
  (denied pat review assign '((id 2) (recipient pat))))

(define-function withdraw ()
  (cwr/mutate--entity lee task 'revoke nil manage)
  (check-access)
  (cwr/mutate--entity lee task 'rename '((summary "Private")) manage)
  (change lee manage assign '((id 2) (recipient lee)))
  (expect 'manager (list (list 'ok 1 initial) (list 'ok 2 assigned) (list 'ok 3 done)
                         (list 'ok 4 closed) (list 'ok 6 final-view)))
  (expect 'worker (list (list 'ok 1 empty) (list 'ok 2 (mine 'assigned))
                        (list 'ok 3 (mine 'done)) (list 'ok 4 empty)))
  (expect 'detail '((ok 1 nil) (ok 2 ((assignee sam) (status assigned)))
                    (ok 3 ((assignee sam) (status done))) (ok 4 nil)))
  (expect 'reviewer (list (list 'ok 1 empty)))
  (expect 'unrelated (list (list 'ok 1 empty)))
  (expect 'beta '((ok 0 nil)))
  (expect 'cancelled (list (list 'ok 1 initial))))
```

## Recover and extend the graph

Reopen the index through each session. The first task last changed at
five even though the graph advanced to six. A second process must see
the same versions, order and permissions before it can extend the schema.

```rbel code
(define-function check-release (checkpoint)
  (check 'task (cwr/execute--entity-query lee manage detail '((id 9)))
         '((assignee lee) (manager lee) (status closed)))
  (check 'release (read-project lee manage) final-view)
  (check-access)
  (with (view (cwr/open--entity-index lee manage)
         limited (cwr/open--entity-index sam work)
         row (view 'read task))
    (check 'task-pin (record/get row 'definition_ref) (first (third detail)))
    (check 'task-name
      (record/get (cwp/resolve--entity-name
                    (cwr/compiled--schema (cwr/entity-plan (cwr/get--graph-state graph)))
                    'planning '~planning/task) 'definition_ref)
      (first (third detail)))
    (check 'checkpoint (record/get row 'checkpoint_ref) checkpoint)
    (check 'version (record/get row 'version_ref) 5)
    (check 'private-summary (record/get (record/get row 'data) 'summary) "Private")
    (check 'order (view 'outgoing project 'tracks) '((alpha task 9) (alpha task 2)))
    (check 'parent (view 'incoming task 'tracks) project)
    (check 'page (view 'latest project 'tracks 1) '((alpha task 2)))
    (check 'hidden-page (limited 'latest project 'tracks 1) nil)
    (check 'hidden-task (limited 'read task) nil)
    (check 'hidden-parent (limited 'incoming task 'tracks) nil))
  (check 'beta (read-project other manage) nil)
  ; One header and one entry for each successful write in this journey.
  (check 'last-commit (second (second (log/read "log" checkpoint))) checkpoint)
  (check 'no-extra-entry (log/read "log" (+ 1 checkpoint)) nil))

(define-function extend ()
  (check 'define (cwr/define--entities lee (team/describe--type 'alpha 'checklist
    '((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73d203277c97)
      (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73d203277c97@01a2c7e6-dd36-7683-8cbe-73d396dd449a)) 'label 'text) '(define)) 7)
  (check 'write (cwr/write--entities lee '(((alpha checklist 1) ((label "Verify")) (lee))) '(edit)) 8)
  (check 'local ((cwr/open--entity-index lee manage) 'read '(alpha checklist 1))
         '((checkpoint_ref 8) (version_ref 8) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73d203277c97@01a2c7e6-dd36-7683-8cbe-73d396dd449a) (data ((label "Verify")))))
  (check 'local-only
    (try reason (cwr/write--entities other '(((beta checklist 1) ((label "Verify")) (lee))) '(edit))
         reason 'unexpected)
    'unknown-entity-type)
  (check-release 8))

(if existing
    (do (check-release 6)
        (extend)
        (rbel/write-text "recovered" rbel/stdout))
    (do (run-release)
        (withdraw)
        (check-release 6)
        (rbel/write-text "committed" rbel/stdout)))
(rbel/write-text (list \lf) rbel/stdout)
```
