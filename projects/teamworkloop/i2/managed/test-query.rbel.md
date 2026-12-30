# Assigning and completing a task

Install the managed revision of the planning pack. The host supplies two
shared tasks at the initial checkpoint. Lee manages both, Sam can finish
work and Pat can review the status. All three have the named grants.

```rbel example=i2-mutations
(do
  (require "~@/areas/cwr/entity-query.rbel.md")
  (require "~@/projects/cwp-launch/examples/projects/team.rbel.md")
  (set graph (team/create--graph 'alpha t t)
       manager (cwr/open--session graph 'lee)
       worker (cwr/open--session graph 'sam)
       reviewer (cwr/open--session graph 'pat)
       manage '(inspect edit manage) work '(see work) review '(review))
  (cwr/commit--entities graph (team/shared--rows)))
=> 1

(do
  (require "~@/projects/teamworkloop/i2/planning/operations.rbel.md")
  (set operations planning-i2/operations)
  (set assign (record/get operations 'mutate_task_assign)
       complete (record/get operations 'mutate_task_complete)
       lookup (record/get operations 'lookup_project)
       before (cwr/get--graph-state graph))
  (define-function attempt (session grants operation input)
    (try reason (cwr/execute--entity-mutation session grants operation input) reason 'unexpected))
  (define-function current ()
    (cwr/execute--entity-query manager manage lookup '((id 1))))
  (define-function incompatible (args result)
    (let (tag parameter name mode inputs selection) assign
      (attempt manager manage
        (list tag parameter name mode (or args inputs) (or result selection))
        '((id 9) (recipient sam)))))
  (list (attempt reviewer review assign '((id 9) (recipient pat)))
        (attempt manager manage assign '((id 9) (recipient stranger)))
        (attempt manager manage assign '((id 9) (recipient "sam")))
        (attempt manager manage assign '((id 9) (recipient sam) (actor lee)))
        (incompatible '((to text recipient)) nil)
        (incompatible nil '(cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73aac37fc5da (status text)))
        (identical? before (cwr/get--graph-state graph))))
=> (permission-denied invalid-action-input invalid-action-input invalid-mutation-bindings incompatible-mutation incompatible-query-field t)

(do
  (set assigned (cwr/execute--entity-mutation manager manage assign '((id 9) (recipient sam))))
  (list (record/get assigned 'result) (current)))
=> (((assignee sam) (manager lee) (status assigned)) ((backlog (((assignee sam) (status assigned)) ((assignee lee) (status ready))))))

(do
  (set checkpoint (cwr/get--graph-state graph))
  (list (attempt reviewer review complete '((id 9)))
        (attempt manager manage complete '((id 9)))
        (identical? checkpoint (cwr/get--graph-state graph))))
=> (permission-denied permission-denied t)

(do
  (set finished (cwr/execute--entity-mutation worker work complete '((id 9))))
  (list (record/get finished 'result) (current)))
=> (((assignee sam) (status done)) ((backlog (((assignee sam) (status done)) ((assignee lee) (status ready))))))
```
