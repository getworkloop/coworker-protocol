# Publishing another task definition

Lee installs the [planning pack](pack.rbel.md). The [generated query](../../../teamworkloop/i2/planning/operations.rbel.md)
and the first records use the same task definition. Use the graph log
adapter with an in-memory log so the example can reopen the graph.

```rbel example=planning-pins
(do
  (require "team.rbel.md")
  (require "~@/areas/cwr/live-query.rbel.md")
  (require "~@/areas/cwr/adapters/graph-log.rbel.md")
  (require "~@/projects/teamworkloop/i2/planning/operations.rbel.md")
  (set entries nil
       log/read (function (cap position)
         (let rows (drop entries position)
           (when rows (list (+ position 1) (first rows)))))
       log/append (function (cap position value)
         (do (set entries (append entries (list value))) (+ position 1))))
  (define-function reopen ()
    (graph-log/open (team/create--graph 'alpha t) "test" "planning"))
  (define-function schema (graph)
    (cwr/compiled--schema (cwr/entity-plan (cwr/get--graph-state graph))))
  (define-function resolve (graph name)
    (cwp/resolve--entity-name (schema graph) 'planning name))
  (define-function backlog (graph)
    (cwr/execute--entity-query (cwr/open--session graph 'sam) '(see)
      planning-i2/query '((id 1))))
  (set graph (reopen) lee (cwr/open--session graph 'lee)
       old (resolve graph '~task))
  (list old (= old (resolve graph '~planning/task))
        (= old (resolve graph '~@/types/task))))
=> (((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73a9647f760d)) t t)

(do
  (cwr/write--entities lee
    '(((alpha project 1) ((name "Release") (backlog ((alpha task 9)))) (lee sam))
      ((alpha task 9) ((summary "Build") (status ready) (project_ref (alpha project 1))) (lee sam)))
    '(edit))
  (set original (backlog graph))
  original)
=> ((backlog (((status ready) (summary "Build")))) (name "Release"))

(do
  (set publication (team/expand--task) notifications nil
       cancel (cwr/subscribe--entity-query (cwr/open--session graph 'sam) '(see)
                planning-i2/query '((id 1))
                (function (status checkpoint value)
                  (bel/push (list status checkpoint value) notifications))))
  (cwr/define--entities lee publication '(define))
  (set latest (resolve graph '~task))
  (cwr/write--entities lee
    (list (list (cwr/create--ref graph 'task 10) '((title "Deploy")) '(lee))) '(edit))
  (list latest (= original (backlog graph))
        (record/get (record/get (record/get (schema graph) 'types) 'task) 'depends)
        (record/get (first (record/get (schema graph) 'relationships)) 'to)))
=> (((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73abd3460745)) t (cwp://01a2c7e6-dd36-7683-8cbe-73ae9d0f2732@01a2c7e6-dd36-7683-8cbe-73af06d71261) cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73a9647f760d)

; A task link cannot reuse a retired scalar or confuse the two pins.
(do
  (set before (cwr/get--graph-state graph))
  (define-function try-link (field target)
    (let link (record/create 'name 'related
                'pin '((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73b431aa635c)
                       (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73b431aa635c@01a2c7e6-dd36-7683-8cbe-73b5f819e752))
                'from (record/get latest 'definition_ref) 'to (record/get target 'definition_ref)
                'ordered-many field 'inverse-one 'parent)
      (try reason (cwr/define--entities lee
                    (record/create 'types nil 'relationships (list link)) '(define))
           reason 'unexpected)))
  (list (try-link 'summary latest) (try-link 'children old)
        (identical? before (cwr/get--graph-state graph)) (= original (backlog graph))))
=> (invalid-relationship-field invalid-relationship-field t t)

(list (= (record/get old 'type_ref) (record/get latest 'type_ref))
      (not (= (record/get old 'definition_ref) (record/get latest 'definition_ref)))
      (= (record/get old 'type_ref)
         (cwp/logical-ref (cwp/pinned-definition (schema graph) (record/get old 'definition_ref))))
      (cwr/execute--entity-query lee '(inspect)
        (list 'entity-query '(id integer) (list (record/get old 'definition_ref) '(status symbol)))
        '((id 10))))
=> (t t t nil)

(cwr/execute--entity-query lee '(inspect)
  (list 'entity-query '(id integer) (list (record/get latest 'definition_ref) '(title text))) '((id 10)))
=> ((title "Deploy"))

(list (try reason (cwr/define--entities lee publication '(define)) reason 'unexpected)
      (try reason (graph-log/open (team/create--graph 'alpha t t) "test" "planning")
           reason 'unexpected))
=> (stale-entity-binding wrong-graph-log)

(do
  (cwr/write--entities lee
    '(((alpha task 9) ((summary "Build") (status ready) (project_ref (alpha project 1))) (lee)))
    '(edit))
  (cancel)
  (reverse notifications))
=> ((ok 1 ((backlog (((status ready) (summary "Build")))) (name "Release"))) (ok 4 ((backlog nil) (name "Release"))))

(do
  (cwr/write--entities lee
    '(((alpha task 9) ((summary "Build") (status ready) (project_ref (alpha project 1))) (lee sam)))
    '(edit))
  (set recovered (reopen) sam (cwr/open--session recovered 'sam)
       writer (cwr/open--session recovered 'lee)
       view (cwr/open--entity-index writer '(inspect)))
  (list (= latest (resolve recovered '~task)) (= original (backlog recovered))
        (record/get (view 'read '(alpha task 9)) 'definition_ref)
        (record/get (view 'read '(alpha task 10)) 'definition_ref)))
=> (t t cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73a9647f760d cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73abd3460745)

(do
  (cwr/write--entities writer
    '(((alpha task 9) ((summary "Build") (status done) (project_ref (alpha project 1))) (lee)))
    '(edit))
  (list (backlog recovered)
        (try reason (cwr/read--resource-version sam '(alpha task 9) 1 '(see)) reason 'unexpected)))
=> (((backlog nil) (name "Release")) resource-unavailable)

(do
  (cwr/define--entities writer (team/describe--type 'alpha 'checklist
      '((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73d203277c97) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73d203277c97@01a2c7e6-dd36-7683-8cbe-73d396dd449a)) 'label 'text) '(define))
  (resolve (reopen) '~@/types/checklist))
=> ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73d203277c97) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73d203277c97@01a2c7e6-dd36-7683-8cbe-73d396dd449a))
```

## Namespace symbols are data

The RBel reader keeps a leading tilde on the symbol. An older reader
would turn it into a composition. Only loader paths use strings here.

```rbel example=planning-symbols
(list (symbol? '~task) (symbol? '~planning/task) (symbol? '~@/types/task)
      (symbol? (second '(ref ~coworker)))
      (identical? (second '(ref ~task)) '~task))
=> (t t t t t)

(do
  (require "~cwp")
  (define-function reject (value)
    (try reason (cwp/resolve--entity-name nil 'planning value) reason 'unexpected))
  (let identity 'cwp://0194e1b7-6cc4-7c93-9458-354552a4d908
    (list (symbol? identity) (reject identity) (reject "~task")
          (reject "~cwp") (reject '(compose no task)))))
=> (t invalid-entity-name invalid-entity-name invalid-entity-name invalid-entity-name)

(do
  (set local-schema
    (cwp/merge--entity-schemas nil
      '((types ((assignment ((publisher alpha) (pin ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73de9056947e) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73de9056947e@01a2c7e6-dd36-7683-8cbe-73e35b71e62f)))
                             (depends ((ref ~coworker))) (fields nil)))
                (person ((publisher alpha) (alias coworker) (pin ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73e45f084012) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73e45f084012@01a2c7e6-dd36-7683-8cbe-73e908b3785d))) (fields nil)))))
        (relationships nil))))
  (list (record/get (record/get (record/get local-schema 'types) 'assignment) 'depends)
        (try reason (cwp/resolve--entity-name local-schema 'alpha '~planning/task)
             reason 'unexpected)))
=> ((cwp://01a2c7e6-dd36-7683-8cbe-73e45f084012@01a2c7e6-dd36-7683-8cbe-73e908b3785d) missing-entity-name)
```

## Two packs publish a task

Support and planning use distinct permanent kinds. A local lookup in
each pack is unambiguous. A caller with both imports must qualify the
name. Even a fresh kind cannot reuse an existing definition ref.

```rbel example=planning-names
(do
  (require "pack.rbel.md")
  (set support (cwp/define--pack
         '((ref support)
           (entity_schema ((types ((ticket ((publisher support) (alias task) (pin ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73ba0e9fc490) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73ba0e9fc490@01a2c7e6-dd36-7683-8cbe-73bb61c04b46))) (fields nil)))))
                           (relationships nil)))))
       bundle (cwp/define--pack
         (record/create 'ref 'team 'includes
           (record/create 'work (planning/define--pack) 'help support)
           'entity_schema
           '((types ((report ((publisher team) (pin ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73ead0c5e856) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73ead0c5e856@01a2c7e6-dd36-7683-8cbe-73efd754ab56))) (fields nil)
                              (depends (~planning/task ~support/task))))))
             (relationships nil))))
       schema (record/get (cwp/compose--pack bundle) 'entity_schema))
  (define-function lookup (scope name)
    (let result nil
      (try reason (set result (cwp/resolve--entity-name schema scope name)) reason result)))
  (list (lookup 'planning '~task) (lookup 'support '~task)
        (lookup 'team '~planning/task) (lookup 'team '~task)
        (lookup 'team '~@/types/task) (lookup 'team '~missing)))
=> (((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73a9647f760d)) ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73ba0e9fc490) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73ba0e9fc490@01a2c7e6-dd36-7683-8cbe-73bb61c04b46)) ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73a9647f760d)) ambiguous-entity-name ambiguous-entity-name missing-entity-name)

(record/get (record/get (record/get schema 'types) 'report) 'depends)
=> (cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73a9647f760d cwp://01a2c7e6-dd36-7683-8cbe-73ba0e9fc490@01a2c7e6-dd36-7683-8cbe-73bb61c04b46)

(try reason
  (cwp/merge--entity-schemas schema
    '((types ((copy ((pin ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73a9647f760d))) (fields nil)))))
      (relationships nil)))
  reason 'unexpected)
=> conflicting-entity-definition

(try reason
  (cwp/merge--entity-schemas nil
    '((types ((task ((pin (task 42)) (fields nil))))) (relationships nil)))
  reason 'unexpected)
=> invalid-entity-schema

(do
  (set renamed (cwp/merge--entity-schemas schema
    '((types nil) (relationships nil)
      (unbind ((support task cwp://01a2c7e6-dd36-7683-8cbe-73ba0e9fc490)))
      (bindings ((support issue cwp://01a2c7e6-dd36-7683-8cbe-73ba0e9fc490))))))
  (list (cwp/resolve--entity-name renamed 'team '~support/issue)
        (cwp/resolve--entity-name renamed 'team '~@/types/task)))
=> (((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73ba0e9fc490) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73ba0e9fc490@01a2c7e6-dd36-7683-8cbe-73bb61c04b46)) ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73a9647f760d)))
```

## One authoritative ref per record

Inspect the committed row, then replay a missing definition, a project
definition on a task and a redundant identity. None can enter the index.
A session supplies the resource, fields and audience only.

```rbel example=planning-record-identity
(do
  (require "team.rbel.md")
  (require "~@/areas/cwr/entity-index.rbel.md")
  (set graph (team/create--graph 'alpha t)
       lee (cwr/open--session graph 'lee)
       before (cwr/get--graph-state graph)
       schema (cwr/compiled--schema (cwr/entity-plan before))
       task (cwp/resolve--entity-name schema 'planning '~task)
       project (cwp/resolve--entity-name schema 'planning '~project)
       input '((alpha task 9) ((summary "Review") (status ready)) (lee)))
  (cwr/write--entities lee (list input) '(edit))
  (set row (first (second (cwr/get--graph-state graph)))
       id (cwr/row-pin row)
       definition (cwp/pinned-definition schema id))
  (list (length row) (symbol? id) (= id (record/get task 'definition_ref))
        (= (cwp/logical-ref definition) (record/get task 'type_ref))))
=> (5 t t t)

(do
  (define-function replay (suffix)
    (let forged (append (take row 4) suffix)
      (try reason
        (cwr/index--changes 'alpha before
          (list 1 (prepend (second before) forged) (third before)))
        reason 'unexpected)))
  (list (replay nil)
        (replay '(cwp://0194e1b7-6cc4-7c93-9458-354552a4d908))
        (replay (list (record/get project 'definition_ref)))
        (replay (list id (record/get task 'type_ref)))
        (try reason
          (cwr/write--entities lee (list (append input (list (record/get project 'type_ref)))) '(edit))
          reason 'unexpected)
        (first (cwr/get--graph-state graph))))
=> (invalid-record-pin invalid-record-pin invalid-record-pin invalid-record-pin invalid-entity-row 1)
```
