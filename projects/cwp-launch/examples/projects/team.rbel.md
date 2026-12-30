# A team with an optional planning pack

Lee can change the graph and Sam can read shared work. The team grants
the same operations whether or not it installs [planning](pack.rbel.md).
Only the included pack can supply the project and task declarations.

```rbel code
(namespace team)
(require "~cwr")
(require "~@/projects/cwp-launch/examples/projects/pack.rbel.md")

(define-function create--graph (name planning?)
  (with (people '(((ref lee) (integrations ((desk local session))) (default_integration desk))
                  ((ref sam) (integrations ((phone local session))) (default_integration phone)))
         team (cwp/define--pack
                (record/create 'ref 'team 'coworkers (map people cwp/define--coworker)
                               'capabilities '(read-resource write-entities define-entities)
                               'includes (when planning? (record/create 'work (planning/define--pack)))))
         setup (record/create 'ref name 'runtime_ref 'local
                              'grants '((inspect lee (read-resource)) (edit lee (write-entities))
                                        (define lee (define-entities)) (see sam (read-resource)))))
    (cwr/create--graph team 'lee setup '((local session nil)))))
(export create--graph)
```

## A local checklist

Lee chooses a type name and a field name while the graph is running.
The declaration uses the same [CWP records](../../../../areas/cwp/entity.rbel.md#entity-schemas)
as an installed pack. No pack supplies these names.

```rbel code
(define-function describe--type (name field kind)
  (let definition (record/create 'pin (list name 20270101) 'fields (record/create field kind))
    (record/create 'types (record/create name definition) 'relationships nil)))
(export describe--type)
```
