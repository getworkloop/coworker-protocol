# Compiled planning operations

Require this document from a host or test. The original planning pack
uses `planning-i2/query`. The managed revision uses the four entries in
`planning-i2/operations`. Regenerate both with [generate.py](../generate.py).

```rbel code
(namespace planning-i2)
; Begin generated query
(set query '(entity-query (id integer) ((project 20270101) (backlog ordered-many (tracks 20270101) project_ref ((task 20270101) (status symbol) (summary text))) (name text))))
; End generated query
(export query)

; Begin generated operations
(set operations '((lookup_project (entity-query (id integer) ((project 20270102) (backlog ordered-many (tracks 20270102) project_ref ((task 20270102) (assignee symbol) (status symbol))))))
       (lookup_task (entity-query (id integer) ((task 20270102) (assignee symbol) (manager symbol) (status symbol))))
       (mutate_task_assign (entity-mutation (id integer) assign update ((to participant recipient)) ((task 20270102) (assignee symbol) (manager symbol) (status symbol))))
       (mutate_task_complete (entity-mutation (id integer) complete update () ((task 20270102) (assignee symbol) (manager symbol) (status symbol))))))
; End generated operations
(export operations)
```

The host supplies the session and grants for each call. For example,
to assign task 9 to Sam, pass the selected operation and its bindings
to CWR.

```lisp
(require "~@/areas/cwr/entity-query.rbel.md")
(require "~@/projects/teamworkloop/i2/planning/operations.rbel.md")
(cwr/execute--entity-mutation manager grants
  (record/get planning-i2/operations 'mutate_task_assign)
  '((id 9) (recipient sam)))
```

Use `mutate_task_complete` with `((id 9))` for the assignee. Read the
project with `cwr/execute--entity-query` and `lookup_project`, binding
`id` to the project key. Both mutation results contain `invocation_ref`
and the caller's visible `result`.
