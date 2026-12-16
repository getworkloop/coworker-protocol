# Function profile test cases

```rbel code
(namespace trace-check)
(def inner (value) (list value))
(def forward (value) (trace-check/inner value))
(def outer ()
  (list (trace-check/inner 'one) (trace-check/inner 'two)))
(def descend (n)
  (if (= n 0) 'done (trace-check/descend (- n 1))))
(def fail () (err 'synthetic-failure))
(export inner)
(export forward)
(export outer)
(export descend)
(export fail)
```
