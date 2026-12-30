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
  (require "~@/projects/teamworkloop/i2/planning/operations.rbel.md")
  (set query planning-i2/query)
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
    (team/describe--type 'demo 'label
      '((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73f66913f98e) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73f66913f98e@01a2c7e6-dd36-7683-8cbe-73f78fa66624)) 'title 'text)
    '(define))
  (= result (run query 1)))
=> t

; A second relationship named after the original pin has no children.
; The compiled query must still follow the original backlog.
(with (schema (record/get (planning/define--pack) 'entity_schema)
       link (first (record/get schema 'relationships))
       shadow (record/with link 'name (cwp/revision-ref link)
                'pin '((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73b431aa634c)
                       (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73b431aa634c@01a2c7e6-dd36-7683-8cbe-73b5f819e751))
                'ordered-many 'archived 'inverse-one 'archive_ref))
  (cwr/define--entities session (record/create 'types nil 'relationships (list shadow)) '(define))
  (= result (run query 1)))
=> t

(cwr/execute--entity-query session '(inspect)
  '(entity-query (key integer)
     (cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73a9647f760d (project_ref inverse-one cwp://01a2c7e6-dd36-7683-8cbe-73b431aa634b@01a2c7e6-dd36-7683-8cbe-73b5f819e750 backlog (cwp://01a2c7e6-dd36-7683-8cbe-73ae9d0f2732@01a2c7e6-dd36-7683-8cbe-73af06d71261 (name text)))))
  '((key 8)))
=> ((project_ref ((name "Release"))))

(do
  (define-function rejected (selection)
    (try reason (run (list 'entity-query '(id integer) selection) 99) reason 'unexpected))
  (list (rejected '(cwp://01a2c7e6-dd36-7683-8cbe-7408b60c547d@01a2c7e6-dd36-7683-8cbe-7409c47ae1ac (name text)))
        (rejected '(cwp://01a2c7e6-dd36-7683-8cbe-73ae9d0f2732@01a2c7f4-af08-7629-a36c-4293c102d737 (name text)))
        (rejected '(cwp://01a2c7e6-dd36-7683-8cbe-73ae9d0f2732@01a2c7e6-dd36-7683-8cbe-73af06d71261 (name symbol)))
        (rejected '(cwp://01a2c7e6-dd36-7683-8cbe-73ae9d0f2732@01a2c7e6-dd36-7683-8cbe-73af06d71261 (backlog ordered-many cwp://01a2c7e6-dd36-7683-8cbe-73b431aa634b@01a2c7f4-af08-7629-a36c-4294fbfc816b project_ref
                                      (cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73a9647f760d (summary text)))))
        (rejected '(cwp://01a2c7e6-dd36-7683-8cbe-73ae9d0f2732@01a2c7e6-dd36-7683-8cbe-73af06d71261 (backlog inverse-one cwp://01a2c7e6-dd36-7683-8cbe-73b431aa634b@01a2c7e6-dd36-7683-8cbe-73b5f819e750 project_ref
                                      (cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73a9647f760d (summary text)))))))
=> (incompatible-query-type incompatible-query-type incompatible-query-field incompatible-query-link incompatible-query-link)
```
