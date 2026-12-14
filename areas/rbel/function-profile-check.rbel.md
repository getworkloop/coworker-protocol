# Function profile test cases

```rbel code
(namespace nil)
(def trace-check/inner (value) (list value))
(def trace-check/forward (value) (trace-check/inner value))
(def trace-check/outer ()
  (list (trace-check/inner 'one) (trace-check/inner 'two)))
(def trace-check/descend (n)
  (if (= n 0) 'done (trace-check/descend (- n 1))))
(def trace-check/fail () (err 'synthetic-failure))

```
