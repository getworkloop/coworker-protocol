# Function profile test cases

The [profiler tests](../../coworkers/rbel-bootstrap/test_function_profile.py)
need calls with predictable shapes. Compare `forward`, which calls
`inner` once, with `outer`, which calls it twice. Use `descend` to
follow recursion and `fail` to see what the profiler records when
a call ends in an error.

```rbel code
(namespace trace-check)
(define-function inner (value) (list value))
(define-function forward (value) (trace-check/inner value))
(define-function outer ()
  (list (trace-check/inner 'one) (trace-check/inner 'two)))
(define-function descend (n)
  (if (= n 0) 'done (trace-check/descend (- n 1))))
(define-function fail () (error 'synthetic-failure))
(export inner)
(export forward)
(export outer)
(export descend)
(export fail)
```
