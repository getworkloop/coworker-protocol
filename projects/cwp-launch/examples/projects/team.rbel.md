# A team with an optional planning pack

Lee can change the graph and Sam can read shared work. The team grants
the same operations whether or not it installs [planning](pack.rbel.md).
Only the included pack can supply the project and task declarations.

```rbel code
(namespace team)
(require "~cwr")
(require "~@/projects/cwp-launch/examples/projects/pack.rbel.md")

(define-function create--graph (name planning? (optional managed))
  (with (people '(((ref lee) (integrations ((desk local session))) (default_integration desk))
                  ((ref sam) (integrations ((phone local session))) (default_integration phone)))
         members (if managed (prepend people '((ref pat) (integrations ((tablet local session)))
                                                 (default_integration tablet))) people)
         team (cwp/define--pack
                (record/create 'ref 'team 'coworkers (map members cwp/define--coworker)
                               'capabilities (append '(read-resource write-entities define-entities)
                                                     (when managed '(draft assign complete revoke rename)))
                               'includes (when planning? (record/create 'work (planning/define--pack managed)))))
         setup (record/create 'ref name 'runtime_ref 'local
                              'grants (append '((inspect lee (read-resource)) (edit lee (write-entities))
                                        (define lee (define-entities)) (see sam (read-resource)))
                                (when managed
                                  '((manage lee (draft assign complete revoke rename))
                                    (work sam (write-entities assign complete))
                                    (review pat (read-resource write-entities assign complete)))))))
    (cwr/create--graph team 'lee setup '((local session nil)))))
(export create--graph)
```

## A local checklist

Lee chooses a type name and a field name while the graph is running.
The declaration uses the same [CWP records](../../../../areas/cwp/entity.rbel.md#entity-schemas)
as an installed pack. No pack supplies these names.

```rbel code
(define-function describe--type (graph-ref name field kind)
  (let definition (record/create 'pin (list name (list graph-ref name 'original)) 'fields (record/create field kind))
    (record/create 'types (record/create name definition) 'relationships nil)))
(export describe--type)
```


## Seed a managed backlog

Use `(team/create--graph 'alpha t t)` and give these rows to the host
writer once. Lee manages both tasks. Pat reviews only the first.

```rbel code
(define-function shared--rows ()
  '(((alpha project 1) ((name "Release") (backlog ((alpha task 9) (alpha task 2)))) (lee sam pat))
              ((alpha task 9) ((summary "Build") (status ready) (manager lee) (assignee lee)
                               (reviewer pat) (project_ref (alpha project 1))) (lee sam pat))
              ((alpha task 2) ((summary "Test") (status ready) (manager lee) (assignee lee)
                               (reviewer lee) (project_ref (alpha project 1))) (lee sam pat))))
(export shared--rows)
```

## Publish a new task definition

The `task_next` kind keeps the original logical task identity. Replace the
binding only if it still selects the original publication. The dependency
on the project resolves when the graph accepts this change.

```rbel code
(define-function expand--task ()
    '((types ((task_next ((pin (task_next (planning task expanded)))
                         (depends ((ref ~project))) (fields ((title text)))))))
      (unbind ((planning task (task (planning task original)))))
      (relationships nil)))
(export expand--task)
```
