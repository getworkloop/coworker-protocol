# Compiled planning operations

Require this document from a host or test. The original planning pack
uses `planning-i2/query`. The managed revision uses the four entries in
`planning-i2/operations`. Regenerate both with [generate.py](../generate.py).

```rbel code
(namespace planning-i2)
; Begin generated query
(set query '(entity-query (id integer) (cwp://01a2c7e6-dd36-7683-8cbe-73ae9d0f2732@01a2c7e6-dd36-7683-8cbe-73af06d71261 (backlog ordered-many cwp://01a2c7e6-dd36-7683-8cbe-73b431aa634b@01a2c7e6-dd36-7683-8cbe-73b5f819e750 project_ref (cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73a9647f760d (status symbol) (summary text))) (name text))))
; End generated query
(export query)

; Begin generated operations
(set operations '((lookup_project (entity-query (id integer) (cwp://01a2c7e6-dd36-7683-8cbe-73ae9d0f2732@01a2c7e6-dd36-7683-8cbe-73b03cce3c12 (backlog ordered-many cwp://01a2c7e6-dd36-7683-8cbe-73b431aa634b@01a2c7e6-dd36-7683-8cbe-73b634905866 project_ref (cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73aac37fc5da (assignee symbol) (status symbol))))))
       (lookup_task (entity-query (id integer) (cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73aac37fc5da (assignee symbol) (manager symbol) (status symbol))))
       (mutate_task_assign (entity-mutation (id integer) assign update ((to participant recipient)) (cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73aac37fc5da (assignee symbol) (manager symbol) (status symbol))))
       (mutate_task_complete (entity-mutation (id integer) complete update () (cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73aac37fc5da (assignee symbol) (manager symbol) (status symbol))))))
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
