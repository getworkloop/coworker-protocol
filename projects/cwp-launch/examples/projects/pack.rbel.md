# Projects and tasks

A project has a name and a backlog of tasks in priority order. Each task
has a summary and a status. The [schema](../../../../areas/cwp/entity.rbel.md#entity-schemas)
lets an app list the backlog or open the project that owns a task.

```rbel code
(namespace planning)
(require "~cwp")

(define-function define--project-types ()
  (record/create
    'project (record/create 'publisher 'planning 'pin '((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73ae9d0f2732) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73ae9d0f2732@01a2c7e6-dd36-7683-8cbe-73af06d71261))
                            'fields (record/create 'name 'text))
    'task (record/create 'publisher 'planning 'pin '((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73a9647f760d))
                         'fields (record/create 'summary 'text 'status 'symbol))))
```

The project records the order in `backlog`. Each task points back to its
project through `project_ref`. A change in priority leaves that reference
intact.

```rbel code
(define-function define--backlog-relationship ()
  (record/create 'name 'tracks 'publisher 'planning 'pin '((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73b431aa634b) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73b431aa634b@01a2c7e6-dd36-7683-8cbe-73b5f819e750))
                 'from '~project 'to '~task
                 'ordered-many 'backlog 'inverse-one 'project_ref))

(define-function define--project-schema ()
  (record/create 'types (define--project-types)
                 'relationships (list (define--backlog-relationship))))
```

## Shared assignments

Pass `t` to `planning/define--pack` for the managed revision. The manager
can assign a ready task to a reader. Only its assignee can finish it.
A reviewer can see the status without seeing the summary or project link.
After completion the manager can reclaim the assignment with `revoke`.
A coworker who only held the assignment then loses access. A subsequent
`rename` tests whether that coworker can still see a private edit.
Each link needs permission at both ends.

```rbel code
(define-function managed-schema ()
  (with (project '((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73ae9d0f2732) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73ae9d0f2732@01a2c7f4-af08-7629-a36c-4293c102d737)) task '((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73aac37fc5da))
         policies
         '((read (manager assignee reviewer))
           (fields ((summary (manager assignee)) (manager (manager))))
           (links ((tracks (manager assignee))))
           (mutations
             ((assign ((mode update) (allow (manager)) (input ((to participant)))
                       (require ((status ready)))
                       (set ((assignee (input to)) (status (constant assigned))))))
              (complete ((mode update) (allow (assignee)) (require ((status assigned)))
                         (set ((status (constant done))))))
              (revoke ((mode update) (allow (manager)) (require ((status done)))
                       (set ((assignee (session actor)) (status (constant closed))))))
              (rename ((mode update) (allow (manager)) (input ((summary text)))
                       (set ((summary (input summary))))))
              (draft ((mode create) (allow readers) (input ((summary text)))
                      (set ((summary (input summary)) (status (constant ready))
                            (manager (session actor)) (assignee (session actor))
                            (reviewer (session actor)))))))))
         types (define--project-types))
    (record/create 'types
      (record/with types
        'project (record/with (record/get types 'project) 'pin project
                   'policy '((read readers) (links ((tracks readers)))
                             (mutations
                               ((retitle ((mode update) (allow readers) (input ((name text)))
                                          (set ((name (input name))))))))))
        'task (record/with (record/get types 'task) 'pin task
                'fields (append (record/get (record/get types 'task) 'fields)
                                '((manager symbol) (assignee symbol) (reviewer symbol)))
                'policy policies))
      'relationships (list (record/with (define--backlog-relationship)
                             'pin '((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73b431aa634b) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73b431aa634b@01a2c7f4-af08-7629-a36c-4294fbfc816b)) 'from (record/get project 'definition_ref)
                             'to (record/get task 'definition_ref))))))

(define-function define--pack ((optional managed))
  (cwp/define--pack
    (record/create 'ref 'planning 'entity_schema
      (cwp/merge--entity-schemas nil (if managed (managed-schema) (define--project-schema))))))
(export define--pack)
```

An app can follow the target pin to find the fields to display for each
task in the backlog.

```rbel example=project-schema
(with (schema (record/get (planning/define--pack) 'entity_schema)
       link (first (record/get schema 'relationships))
       target (record/get link 'to)
       task (cwp/pinned-definition schema target))
  (list (record/get link 'ordered-many) (record/get link 'inverse-one)
        (= target (cwp/revision-ref task)) (record/get task 'fields)))
=> (backlog project_ref t ((summary text) (status symbol)))
```
