# Reading the project backlog

Install the [planning pack](../../../cwp-launch/examples/projects/pack.rbel.md)
in a team graph. The first task in priority order has the larger key.
A private task sits between the two visible tasks.

```rbel example=i2-planning
(do
  (require "~@/areas/cwr/entity-query.rbel.md")
  (require "~@/projects/cwp-launch/examples/projects/team.rbel.md")
  (set graph (team/create--graph 'demo t)
       session (cwr/open--session graph 'lee))
  (cwr/write--entities session
    '(((demo project 1) ((name "Release") (backlog ((demo task 8) (demo task 9) (demo task 3)))) (lee))
      ((demo project 2) ((name "Private") (backlog nil)) (sam))
      ((demo task 3) ((summary "Ship") (status ready) (project_ref (demo project 1))) (lee))
      ((demo task 8) ((summary "Review") (status open) (project_ref (demo project 1))) (lee))
      ((demo task 9) ((summary "Secret") (status open) (project_ref (demo project 1))) (sam)))
    '(edit)))
=> 1

(do
  ; Begin generated query
  (set query '(entity-query (id integer) ((project 20270101) (backlog ordered-many (tracks 20270101) project_ref ((task 20270101) (status symbol) (summary text))) (name text))))
  ; End generated query
  (define-function run (value key)
    (cwr/execute--entity-query session '(inspect) value (record/create 'id key)))
  (set result (run query 1))
  result)
=> ((backlog (((status open) (summary "Review")) ((status ready) (summary "Ship")))) (name "Release"))

(list (run query 2) (run query 99)
      (try reason (cwr/execute--entity-query session '(edit) query '((id 1))) reason 'unexpected)
      (try reason (run query "1") reason 'unexpected))
=> (nil nil permission-denied invalid-entity-query)

(try reason
  (let other (cwr/open--session (team/create--graph 'empty nil) 'lee)
    (cwr/execute--entity-query other '(inspect) query '((id 1))))
  reason 'unexpected)
=> incompatible-query-type

(do
  (cwr/define--entities session
    (team/describe--type 'label 'title 'text)
    '(define))
  (= result (run query 1)))
=> t

(cwr/execute--entity-query session '(inspect)
  '(entity-query (key integer)
     ((task 20270101) (project_ref inverse-one (tracks 20270101) backlog ((project 20270101) (name text)))))
  '((key 8)))
=> ((project_ref ((name "Release"))))

(do
  (define-function rejected (selection)
    (try reason (run (list 'entity-query '(id integer) selection) 99) reason 'unexpected))
  (list (rejected '((missing 20270101) (name text)))
        (rejected '((project 20270102) (name text)))
        (rejected '((project 20270101) (name symbol)))
        (rejected '((project 20270101) (backlog ordered-many (tracks 20270102) project_ref
                                      ((task 20270101) (summary text)))))
        (rejected '((project 20270101) (backlog inverse-one (tracks 20270101) project_ref
                                      ((task 20270101) (summary text)))))))
=> (incompatible-query-type incompatible-query-type incompatible-query-field incompatible-query-link incompatible-query-link)
```
