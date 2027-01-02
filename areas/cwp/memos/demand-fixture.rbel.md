# A live task component fixture

Use the [reader examples](task-components.rbel.md) as component declarations.
The published project has one ordered backlog. The two logical
collections partition that relationship by the authorized derived
predicate. They do not prescribe any of the displayed columns.

```rbel code
(namespace demand-test)
(require "task-components.rbel.md")
(require "task-entity.rbel.md")
(require "~@/projects/teamworkloop/i2/demand.rbel.md")
(set bindings '((backlog (backlog (pending? t) nil))
                (completed (backlog (pending? nil) nil))))
(set plan (i2/compile--demand planning/publication 'planning '~project bindings
            task-components/page))
(set initial (task-components/mount-page))
(set layout (i2/compile--disclosures planning/publication 'planning '~project bindings
              task-components/disclosure-page))
(export layout)
(export initial)
(export plan)

(define-function uuid (n)
  (append "01940000-0000-7000-8000-000000000" (to-text n)))

(define-function revision (id version)
  (text-to-symbol (append "cwp://" id "@" (uuid version))))
(export revision)

(define-function fixture ()
  (with (graph (planning/create--graph) lee (cwr/open--session graph 'lee))
    (planning/write--project lee (revision (third planning/project) 132) "Acme" nil)
    (each n '(101 102 103 104 105 106 107 108)
      (cwr/mutate--entity lee (list 'release 'task (uuid n)) 'draft
        (record/create 'project planning/project 'summary (to-text n) 'reviewer 'pat)
        '(manage) (revision (uuid n) (+ n 100)) (revision (third planning/project) (+ n 200))))
    graph))
(export fixture)

(define-function finish (graph n)
  (let item (list 'release 'task (uuid n))
    (cwr/mutate--entity (cwr/open--session graph 'lee) item 'assign '((to sam)) '(manage)
      (revision (uuid n) (+ n 300)))
    (cwr/mutate--entity (cwr/open--session graph 'sam) item 'complete nil '(work)
      (revision (uuid n) (+ n 400)))))
(export finish)

(define-function group (graph compiled meter)
  (cwr/open--demand (cwr/open--session graph 'lee) '(manage) compiled (third planning/project) meter))
(export group)

(define-function toggle (mounts page position)
  (with (tree (render/tree (task-components/disclosure-page mounts page))
         stack (first (drop (third tree) position))
         event (record/get (second (first (third stack))) 'onClick))
    (task-components/update-page mounts event)))
(export toggle)

(define-function counts (meter)
  (map '(root relationship candidate predicate project assignee available subscribe unsubscribe)
    (function (key) (length (filter (first meter) (function (event) (= key event)))))))
(export counts)
```
