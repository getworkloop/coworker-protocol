# Publishing another task definition

Lee installs the [planning pack](pack.rbel.md). The [generated query](../../../teamworkloop/i2/planning/operations.rbel.md)
and the first records use the same task definition. Use the graph log
adapter with an in-memory log so the example can reopen the graph.

```rbel example=planning-pins
(do
  (require "team.rbel.md")
  (require "~@/areas/cwr/entity-query.rbel.md")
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
=> ((task (planning task original)) t t)

(do
  (cwr/write--entities lee
    '(((alpha project 1) ((name "Release") (backlog ((alpha task 9)))) (lee sam))
      ((alpha task 9) ((summary "Build") (status ready) (project_ref (alpha project 1))) (lee sam)))
    '(edit))
  (set original (backlog graph))
  original)
=> ((backlog (((status ready) (summary "Build")))) (name "Release"))

(do
  (set publication (team/expand--task))
  (cwr/define--entities lee publication '(define))
  (set latest (resolve graph '~task))
  (cwr/write--entities lee
    (list (list (cwr/create--ref graph (first latest) 9) '((title "Deploy")) '(lee))) '(edit))
  (list latest (= original (backlog graph))
        (record/get (record/get (record/get (schema graph) 'types) 'task_next) 'depends)
        (record/get (first (record/get (schema graph) 'relationships)) 'to)))
=> ((task_next (planning task expanded)) t ((project (planning project original))) (task (planning task original)))

(cwr/execute--entity-query lee '(inspect)
  (list 'entity-query '(id integer) (list latest '(title text))) '((id 9)))
=> ((title "Deploy"))

(list (try reason (cwr/define--entities lee publication '(define)) reason 'unexpected)
      (try reason (graph-log/open (team/create--graph 'alpha t t) "test" "planning")
           reason 'unexpected))
=> (stale-entity-binding wrong-graph-log)

(do
  (set recovered (reopen) sam (cwr/open--session recovered 'sam)
       writer (cwr/open--session recovered 'lee)
       view (cwr/open--entity-index writer '(inspect)))
  (list (= latest (resolve recovered '~task)) (= original (backlog recovered))
        (record/get (view 'read '(alpha task 9)) 'type)
        (record/get (view 'read '(alpha task_next 9)) 'type)))
=> (t t (task (planning task original)) (task_next (planning task expanded)))

(do
  (cwr/write--entities writer
    '(((alpha task 9) ((summary "Build") (status done) (project_ref (alpha project 1))) (lee)))
    '(edit))
  (list (backlog recovered)
        (try reason (cwr/read--resource-version sam '(alpha task 9) 1 '(see)) reason 'unexpected)))
=> (((backlog nil) (name "Release")) resource-unavailable)

(do
  (cwr/define--entities writer (team/describe--type 'alpha 'checklist 'label 'text) '(define))
  (resolve (reopen) '~@/types/checklist))
=> (checklist (alpha checklist original))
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
      '((types ((assignment ((pin (assignment (alpha assignment initial)))
                             (depends ((ref ~coworker))) (fields nil)))
                (person ((pin (person (alpha coworker initial))) (fields nil)))))
        (relationships nil))))
  (list (record/get (record/get (record/get local-schema 'types) 'assignment) 'depends)
        (try reason (cwp/resolve--entity-name local-schema 'alpha '~planning/task)
             reason 'unexpected)))
=> (((person (alpha coworker initial))) missing-entity-name)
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
           (entity_schema ((types ((ticket ((pin (ticket (support task original))) (fields nil)))))
                           (relationships nil)))))
       bundle (cwp/define--pack
         (record/create 'ref 'team 'includes
           (record/create 'work (planning/define--pack) 'help support)
           'entity_schema
           '((types ((report ((pin (report (team report initial))) (fields nil)
                              (depends (~planning/task ~support/task))))))
             (relationships nil))))
       schema (record/get (cwp/compose--pack bundle) 'entity_schema))
  (define-function lookup (scope name)
    (let result nil
      (try reason (set result (cwp/resolve--entity-name schema scope name)) reason result)))
  (list (lookup 'planning '~task) (lookup 'support '~task)
        (lookup 'team '~planning/task) (lookup 'team '~task)
        (lookup 'team '~@/types/task) (lookup 'team '~missing)))
=> ((task (planning task original)) (ticket (support task original)) (task (planning task original)) ambiguous-entity-name ambiguous-entity-name missing-entity-name)

(record/get (record/get (record/get schema 'types) 'report) 'depends)
=> ((task (planning task original)) (ticket (support task original)))

(try reason
  (cwp/merge--entity-schemas schema
    '((types ((copy ((pin (copy (planning task original))) (fields nil)))))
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
      (unbind ((support task (ticket (support task original)))))
      (bindings ((support issue (ticket (support task original))))))))
  (list (cwp/resolve--entity-name renamed 'team '~support/issue)
        (cwp/resolve--entity-name renamed 'team '~@/types/task)))
=> ((ticket (support task original)) (task (planning task original)))
```
