# Projects and tasks

A project has a name and a backlog of tasks in priority order. Each task
has a summary and a status. The [schema](../../../../areas/cwp/entity.rbel.md#entity-schemas)
lets an app list the backlog or open the project that owns a task.

```rbel code
(namespace planning)
(require "~cwp")

(define-function define--project-types ()
  (record/create
    'project (record/create 'pin '(project 20270101)
                            'fields (record/create 'name 'text))
    'task (record/create 'pin '(task 20270101)
                         'fields (record/create 'summary 'text 'status 'symbol))))
```

The project records the order in `backlog`. Each task points back to its
project through `project_ref`. A change in priority leaves that reference
intact.

```rbel code
(define-function define--backlog-relationship ()
  (record/create 'pin '(tracks 20270101)
                 'from '(project 20270101) 'to '(task 20270101)
                 'ordered-many 'backlog 'inverse-one 'project_ref))

(define-function define--project-schema ()
  (record/create 'types (define--project-types)
                 'relationships (list (define--backlog-relationship))))
(define-function define--pack ()
  (cwp/define--pack
    (record/create 'ref 'planning 'entity_schema (define--project-schema))))
(export define--pack)
```

An app can follow the target pin to find the fields to display for each
task in the backlog.

```rbel example=project-schema
(with (schema (record/get (planning/define--pack) 'entity_schema)
       link (first (record/get schema 'relationships))
       target (record/get link 'to)
       task (record/get (record/get schema 'types) (first target)))
  (list (record/get link 'ordered-many) (record/get link 'inverse-one)
        (= target (record/get task 'pin)) (record/get task 'fields)))
=> (backlog project_ref t ((summary text) (status symbol)))
```
