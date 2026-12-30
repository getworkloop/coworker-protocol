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
(define-function describe--type (graph-ref name pin field kind)
  (let definition (record/create 'pin pin 'publisher graph-ref 'fields (record/create field kind))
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

The logical task UUID stays fixed. Select the new publication only if
the current revision still matches the one Lee inspected. Bind the
project dependency at the checkpoint that accepts this registration.

```rbel code
(define-function expand--task ()
  '((types ((task ((pin ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73abd3460745)))
                   (publisher planning)
                   (depends ((ref ~project))) (fields ((title text)))))))
    (replaces ((task cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73a9647f760d)))
    (relationships nil)))
(export expand--task)
```
