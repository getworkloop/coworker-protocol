# Eager and mounted project reads

The same graph contains seven open tasks followed by one completed
task. Include activation, delivery, drawing and cancellation. The header,
navigation, footer and both sections come from the real named-child
page. The second draw uses the mounted layout. Check the entire ready
tree against the equivalent slice of the eager result.

```rbel code
(require "demand-fixture.rbel.md")
(set graph (demand-test/fixture))
(demand-test/finish graph 108)
(set eager '((backlog (0 8)) (completed (0 8))))
(set ready (i2/active--windows demand-test/layout demand-test/initial '(0 2) nil))

(define-function read-page (requests)
  (with (meter (list nil) result nil
         group (demand-test/group graph demand-test/plan meter)
         lease (group (function (status at value) (set result value))))
    (lease requests)
    (lease 'release)
    (list result (demand-test/counts meter))))

(set full (first (read-page eager)))
(define-function slice-page (page)
  (record/create 'name (record/get page 'name) 'backlog (drop (record/get page 'backlog) 5)))
(set expected (slice-page full))
(define-function draw (data)
  (render/tree (task-components/disclosure-page demand-test/initial data)))
(set reference (draw expected))
(define-function check-eager ()
(let (page counts) (read-page eager)
  (and (= page full) (= reference (draw (slice-page page)))
       (= 7 (length (record/get page 'backlog))) (= 1 (length (record/get page 'completed)))
       (= counts '(1 2 16 16 8 7 7 1 1))))
)
(define-function check-ready ()
(let (page counts) (read-page ready)
  (and (= expected page) (= reference (draw page)) (= counts '(1 1 3 3 2 2 2 1 1))))
)
```

```rbel id=eager example calls=3
(check-eager)
=> t
```

```rbel id=mounted example calls=3
(check-ready)
=> t
```
