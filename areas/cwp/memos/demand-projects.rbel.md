# Projects on the serial CWR writer

```rbel code
(namespace demand-projects)
(require "demand-fixture.rbel.md")
(require "task-component-acceptance.rbel.md")
(set mapped (i2/compile--mapped planning/publication 'planning '~project
              '((backlog (backlog nil nil))) task-components/project-list))
(export mapped)

(define-function fixture ()
  (with (graph (planning/create--graph) lee (cwr/open--session graph 'lee))
    (each project (append task-checks/projects (list (second task-checks/replaced)))
      (planning/write--project lee (record/get project 'revision_ref) (record/get project 'name) nil))
    (cwr/mutate--entity lee planning/item 'draft
      (record/create 'project planning/project 'summary "Ship" 'reviewer 'pat)
      '(manage) (demand-test/revision (third planning/item) 131)
      (demand-test/revision (third planning/project) 140))
    graph))
(export fixture)

(define-function rename (lee)
  (planning/write--project lee (record/get (second task-checks/renamed) 'revision_ref)
    "Acme Labs" '(cwp://01940000-0000-7000-8000-000000000031)))
(export rename)

(define-function keys (items (optional entry))
  (map items (function (item) (task-components/project-key item entry))))
(export keys)
```
