# Watch a shared task

Run `coworkers/bin/rbel test --dir projects/teamworkloop/i2/managed i2-live`.
The [team](../../../cwp-launch/examples/projects/team.rbel.md) supplies the
roles, policies and shared rows. Use the [compiled operations](../planning/operations.rbel.md)
for both sides of the interaction. The only observations after subscribing
are the replacements pushed into each receiver.

```rbel example=i2-live
(do
  (require "~@/areas/cwr/live-query.rbel.md")
  (require "~@/projects/cwp-launch/examples/projects/team.rbel.md")
  (require "~@/projects/teamworkloop/i2/planning/operations.rbel.md")
  (set graph (team/create--graph 'alpha t t)
       lee (cwr/open--session graph 'lee) sam (cwr/open--session graph 'sam)
       manager '(inspect edit manage) worker '(see work)
       task (record/get planning-i2/operations 'lookup_task)
       project (record/get planning-i2/operations 'lookup_project)
       assign (record/get planning-i2/operations 'mutate_task_assign)
       complete (record/get planning-i2/operations 'mutate_task_complete))
  (cwr/commit--entities graph
    (append (team/shared--rows)
      '(((alpha project 3) ((name "Other") (backlog nil)) (lee sam)))))
  (define-function watch (session grants query key inbox)
    (cwr/subscribe--entity-query session grants query (record/create 'id key)
      (function (status checkpoint value)
        (bel/xar inbox (prepend (first inbox) (list status checkpoint value))))))
  (set detail (list nil) backlog (list nil) mine (list nil) other (list nil) shared (list nil)
       stop-detail (watch lee manager task 9 detail)
       stop-backlog (watch lee manager project 1 backlog)
       stop-mine (watch sam worker project 1 mine)
       stop-shared (watch sam worker task 9 shared)
       stop-other (watch lee manager project 3 other))
  (define-function latest () (map (list detail backlog mine) (function (box) (first (first box)))))
  (define-function counts () (map (list detail backlog mine other) (function (box) (length (first box)))))
  (latest))
=> ((ok 1 ((assignee lee) (manager lee) (status ready))) (ok 1 ((backlog (((assignee lee) (status ready)) ((assignee lee) (status ready)))))) (ok 1 ((backlog nil))))

; Neither public read accepts a caller-owned dependency cell. A hidden
; task must stay private even though changes to it can refresh the view.
(with (reads (list nil))
  (safe (cwr/execute--entity-query sam worker project '((id 1)) reads))
  (safe ((cwr/open--entity-index sam worker reads) 'outgoing '(alpha project 1) 'tracks))
  (first reads))
=> nil

(do
  (define-function attempt (session grants recipient)
    (try reason
      (cwr/execute--entity-mutation session grants assign (record/create 'id 9 'recipient recipient))
      reason 'unexpected))
  (list (attempt sam worker 'sam) (attempt lee manager 'stranger) (counts)))
=> (permission-denied invalid-action-input (1 1 1 1))

(do
  (cwr/execute--entity-mutation lee manager assign '((id 9) (recipient sam)))
  (latest))
=> ((ok 2 ((assignee sam) (manager lee) (status assigned))) (ok 2 ((backlog (((assignee sam) (status assigned)) ((assignee lee) (status ready)))))) (ok 2 ((backlog (((assignee sam) (status assigned)))))))

(do
  (cwr/execute--entity-mutation sam worker complete '((id 9)))
  (latest))
=> ((ok 3 ((assignee sam) (manager lee) (status done))) (ok 3 ((backlog (((assignee sam) (status done)) ((assignee lee) (status ready)))))) (ok 3 ((backlog (((assignee sam) (status done)))))))

(do
  (stop-detail)
  (cwr/mutate--entity lee '(alpha task 9) 'revoke nil manager)
  (cwr/mutate--entity lee '(alpha task 9) 'rename '((summary "Private")) manager)
  (list (first (first mine)) (counts) (reverse (first shared))))
=> ((ok 4 ((backlog nil))) (3 4 4 1) ((ok 1 nil) (ok 2 ((assignee sam) (status assigned))) (ok 3 ((assignee sam) (status done))) (ok 4 nil)))

(do
  (stop-shared)
  (stop-mine)
  (stop-backlog)
  (stop-other)
  (counts))
=> (3 4 4 1)
```
