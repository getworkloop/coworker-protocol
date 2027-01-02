# Static component demand

The first two plans reproduce the prior kitchen-sink selections,
including order and gates. Both use the same published relationship.
The compact branch must omit assignee and action projections even
when another call site specializes the list with the standard row.

```rbel example=static-plans
(do
  (require "demand-fixture.rbel.md")
  (with (plan demand-test/plan layout demand-test/layout
         branches (third plan)
         describe (function ((alias link fields predicate guard))
                    (list alias fields predicate guard)))
    (list (second plan) (map branches describe)
          (= (second (first branches)) (second (second branches)))
          (= branches (third (first layout))) (second (first layout))
          (second layout))))
=> ((name) ((backlog (summary assignee status available) (pending? t) nil)
             (completed (summary status) (pending? nil) nil))
    t t nil ((completed completed) (backlog backlog)))
```

The compiler sees the Acme Labs arm without a sample project. Follow the captured helper through a shadowing
binding, including a direct function-valued compact row. Compare the
inferred gate with the live rename in [demand-authorization](test-demand.rbel.md).

```rbel example=static-unseen
(do
  (require "task-components.rbel.md")
  (require "~@/projects/teamworkloop/i2/discovery.rbel.md")
  (with (field 'name
         ready? (function (p) (= (record/get p field) "Acme Labs"))
         tasks task-components/~task-list compact task-components/~compact-task-row
         render-project
         (function (p)
           (let field 'wrong
             (when (ready? p)
               <tasks `((tasks ,(record/get p 'backlog)) (row ,compact)) />))))
    (i2/discover '((backlog (backlog nil nil))) render-project nil)))
=> ((nil name nil)
          (nil backlog ((guard (name "Acme Labs"))))
          (backlog summary ((guard (name "Acme Labs"))))
          (backlog status ((guard (name "Acme Labs")))))
```

A row condition may change across revisions. Retain both scalar arms
in the possible selection for an active row. Never call the effectful
component, and reject computed keys and unknown call targets.

```rbel example=static-boundaries
(do
  (require "~@/projects/teamworkloop/i2/discovery.rbel.md")
  (with (writes nil
         inspect (function (f) (i2/discover nil f nil))
         reject (function (f) (try reason (inspect f) reason 'accepted))
         row (function (item)
               (if (= (record/get item 'status) 'rare)
                   (record/get item 'reviewer)
                   (record/get item 'summary))))
    (list (map (inspect row) second)
          (reject (function (p) (record/get p (record/get p 'selector))))
          (reject (function (p) (let row (record/get p 'row) <row p />)))
          (reject (function (p) (set writes t)))
          writes)))
=> ((status reviewer summary) dynamic-component-field (dynamic-component-call column)
    (unsupported-component-operation set) nil)
```

## Reject unrepresentable plans

A negative or arbitrary test has no equivalent in the current CWR
owner predicate. The compiler cannot turn it into an unconditional
window. Check invalid schema names separately from dynamic syntax.

```rbel example=static-diagnostics
(do
  (require "task-entity.rbel.md")
  (require "~@/projects/teamworkloop/i2/demand.rbel.md")
  (with (compile (function (f)
                   (try reason
                     (i2/compile--demand planning/publication 'planning '~project
                       '((backlog (backlog nil nil))) f)
                     reason 'accepted)))
    (list (compile (function (p) (record/get p 'missing)))
          (compile (function (p)
                     (when (contains? '("A" "B") (record/get p 'name))
                       (map (record/get p 'backlog)
                         (function (item) (record/get item 'summary)))))))))
=> ((unknown-component-field nil missing)
    (unsupported-collection-condition backlog (unknown)))
```

## Derive the selection from the row

Swap just the row body while keeping its input and collection fixed.
A row expecting a project must fail before the list reads any data.

```rbel example=static-typed-inputs
(do
  (require "task-entity.rbel.md")
  (require "task-components.rbel.md")
  (require "~@/projects/teamworkloop/i2/demand.rbel.md")
  (define-component ~title ((task ~task)) (record/get task 'summary))
  (define-component ~badge ((task ~task)) (record/get task 'status))
  (define-component ~wrong ((task ~project)) (record/get task 'summary))
  (with (tasks task-components/~task-list
         fields (function (row)
                  (let plan (i2/compile--demand planning/publication 'planning '~project
                                '((backlog (backlog nil nil)))
                                (function (p)
                                  <tasks `((tasks ,(record/get p 'backlog)) (row ,row)) />))
                      (third (first (third plan))))))
    (list (fields ~title) (fields ~badge) (try reason (fields ~wrong) reason 'accepted))))
=> ((summary) (status) (component-type-mismatch ~project))
```
