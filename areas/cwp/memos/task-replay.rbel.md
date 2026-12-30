# Reopen the task graph

Run the [task example](task-entity.rbel.md) with a durable log. The first
process writes the task, renames its project and upgrades the definition.
The second opens the same file with fresh sessions. Both read the stored
draft and the completed task. A replay can only pass if CWR rebuilds
the index and still enforces the saved relationship policy.

```sh
cargo build --locked --manifest-path projects/rbel-log/Cargo.toml
database=$(mktemp)
projects/rbel-log/target/debug/rbel-log "$database" areas/cwp/memos/task-replay.rbel.md
projects/rbel-log/target/debug/rbel-log "$database" areas/cwp/memos/task-replay.rbel.md
```

Use a historical read for the empty assignee. Lee can see the link
at both checkpoints. Pat cannot see it at either. The current query
selects the same status and assignee for both readers, then only status
for Lee. Sam still sees the completed task and its false pending flag.

```rbel code
(namespace task-log)
(require "~@/areas/cwp/memos/task-entity.rbel.md")
(require "~@/areas/cwr/adapters/graph-log.rbel.md")

(define-function verify (graph)
  (with (lee (cwr/open--session graph 'lee)
         sam (cwr/open--session graph 'sam)
         pat (cwr/open--session graph 'pat)
         draft 'cwp://01940000-0000-7000-8000-000000000031@01940000-0000-7000-8000-000000000041
         current 'cwp://01940000-0000-7000-8000-000000000031
         read (function (session address grants)
                (record/get (cwr/read--entity-path session address grants) 'data))
         saved (read lee draft '(manage))
         reviewed (read pat draft '(review))
         completed (read sam current '(work))
         schema (planning/schema-of graph)
         old (cwp/revision-ref planning/published-task)
         latest (cwp/resolve--entity-name schema 'planning '~task))
    (unless (and (= (first (cwr/get--graph-state graph)) 6)
                 (= (record/get latest 'definition_ref)
                    'cwp://01940000-0000-7000-8000-000000000001@01940000-0000-7000-8000-000000000021)
                 (= (cwp/pinned-definition schema old) planning/published-task)
                 (= (planning/project-names lee) '("Release" "Launch")))
      (error 'unexpected-publication))
    (unless (and (= (planning/count-views lee pat) '(1 0 ((name "Release"))))
                 (all? '(project manager assignee reviewer)
                   (function (key)
                     (let pin (cwp/relationship-pin planning/published-task key)
                       (and pin (= (cwp/pinned-relationship schema (record/get pin 'definition_ref))
                                   (cwp/published-relationship planning/published-task key)))))))
      (error 'unexpected-dependencies))
    (unless (and (= (record/get saved 'assignee 'missing) nil)
                 (= (record/get reviewed 'assignee 'missing) 'missing)
                 (= (record/get reviewed 'status) 'ready)
                 (= (planning/check--selection lee pat)
                    '(((status done) (assignee sam)) ((status done)) ((status done))))
                 (= (get 'pending? completed) '(pending? nil))
                 (= (record/get completed 'manager) 'lee)
                 (= (record/get completed 'reviewer) 'pat)
                 (= (record/get completed 'assignee) 'sam))
      (error 'unexpected-role-projection))
    (unless (and (not (cwr/execute--entity-query sam '(work) planning/query planning/filters))
                 (= (cwr/execute--entity-query sam '(work) planning/query '((assignee sam) (status done)))
                    '(((status done))))
                 (not (cwr/execute--entity-query pat '(review) planning/query '((assignee sam) (status done)))))
      (error 'unexpected-index))))

(with (existing (log/read "log" 0)
       graph (graph-log/open (planning/create--graph) "log" "planning-task-v1"))
  (unless existing
    (let story (planning/run--example graph)
      (unless (= (record/get story 'events) '((ok 1 nil) (ok 3 (((status assigned)))) (ok 4 nil)))
        (error 'unexpected-deliveries))))
  (verify graph)
  (rbel/write-text (if existing "Replayed task" "Created task") rbel/stdout)
  (rbel/write-text (list \lf) rbel/stdout))
```
