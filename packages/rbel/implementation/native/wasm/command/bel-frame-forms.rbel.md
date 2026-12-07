# Reducing state changes to evaluator tasks

A state change is scheduled as a task so the evaluator can resolve the place and resume the caller with the result.

```rbel code
; Places use the same continuations as ordinary expressions. In a suspended
; assignment the value and any operands already evaluated stay in its frame.
(def bf-set (args env ctx k)
  (if args
    (let rest (cdr args)
      (let assign
        (bf-then (fn (value next)
          (bf-place (car args) t env ctx
            (bf-then (fn (location done)
              (do (bw-store (id (mx-second location) 'a) (car location) value ctx)
                  (if (cdr rest) (bf-set (cdr rest) env ctx done)
                    (bf-return value ctx done)))) next))) k)
        (if rest (bf-eval (car rest) env ctx assign) (bf-return t ctx assign))))
    (bf-return nil ctx k)))

(def bf-place-if (args create env ctx k)
  (if args
    (if (cdr args)
      (bf-eval (car args) env ctx
        (bf-then (fn (yes next)
          (if yes (bf-place (mx-second args) create env ctx next)
            (bf-place-if (cdr (cdr args)) create env ctx next))) k))
      (bf-place (car args) create env ctx k))
    (err 'unsupported-place)))

(def bf-place-seq (args create env ctx k)
  (if args
    (if (cdr args)
      (bf-eval (car args) env ctx
        (bf-then (fn (ignored next) (bf-place-seq (cdr args) create env ctx next)) k))
      (bf-place (car args) create env ctx k))
    (err 'unsupported-place)))

(def bf-place (form create env ctx k)
  (if (if (id (type form) 'symbol) t (mx-uvar form ctx))
        (if (mx-member form '(nil t o apply)) (err 'constant-place)
          (bf-return (bw-variable-place form create env ctx) ctx k))
      (mx-pair form)
        (if (id (car form) 'if) (bf-place-if (cdr form) create env ctx k)
            (if (id (car form) 'do) (id (mx-binding 'do env ctx) nil) nil)
              (bf-place-seq (cdr form) create env ctx k)
            (bf-eval (car form) env ctx
              (bf-then (fn (op next)
                (if (mx-tag op 'mac)
                  (bf-place-expansion op (cdr form) create env ctx next)
                  (bf-values (cdr form) env ctx nil
                    (bf-then (fn (args done) (bf-call-place op args create env ctx done)) next)))) k)))
      (err 'unsupported-place)))

(def bf-place-expansion (op forms create env ctx k)
  (bf-expand op forms env ctx
    (bf-then (fn (place next) (bf-place place create env ctx next)) k)))

(def bf-call-place (op args create env ctx k)
  (if (id op 'apply)
        (if args
          (bf-call-place (car args) (if (cdr args) (mx-apply-args (cdr args) nil) nil) create env ctx k)
          (err 'invalid-apply-arguments))
      (mx-tag op 'mac) (bf-place-expansion op (mx-quotes args) create env ctx k)
      (mx-tag op 'prim)
        (if (mx-member (mx-third op) '(car cdr))
          (let cell (mx-unary-form (join op args))
            (if (mx-pair cell)
              (bf-return (mx-list cell (if (id (mx-third op) 'car) 'a 'd)) ctx k)
              (err 'expected-pair-place)))
          (err 'unsupported-place))
      (mx-tag op 'tab)
        (bf-call (mx-lookup 'tabloc env ctx t) (mx-list op (mx-unary-form (join op args))) env ctx
          (bf-then (fn (cell next) (bf-return (mx-list cell 'd) ctx next)) k))
      (mx-tag op 'clo)
        (bf-extend (mx-fourth op) args (mx-third op) ctx
          (bf-then (fn (bindings next) (bf-place (mx-fifth op) create bindings ctx next)) k))
      (bf-virtual op args env ctx
        (bf-then (fn (place next) (bf-place place create env ctx next)) k))))

; Unquoting evaluates arbitrary Bel code. Keep the partial template in a
; frame so resuming from a comma or splice does not evaluate its prefix again.
(def bf-bq (form nesting env ctx k)
  (if (mx-pair form)
    (let op (car form)
      (if (id op 'bquote)
            (bf-bq (mx-unary-form form) (join t nesting) env ctx
              (bf-then (fn (inner next) (bf-return (mx-list 'bquote inner) ctx next)) k))
          (mx-member op '(comma comma-at))
            (let inner (mx-unary-form form)
              (if nesting
                (if (if (cdr nesting) nil (mx-splice inner))
                  (bf-eval (mx-unary-form inner) env ctx
                    (bf-then (fn (value next) (bf-return (join op value) ctx next)) k))
                  (bf-bq inner (cdr nesting) env ctx
                    (bf-then (fn (value next) (bf-return (mx-list op value) ctx next)) k)))
                (if (id op 'comma) (bf-eval inner env ctx k) (err 'splice-outside-list))))
          (let splice (if nesting nil (mx-splice op))
            (let finish-head
              (bf-then (fn (head next)
                (let finish-tail
                  (bf-then (fn (tail done)
                    (bf-return (if splice (mx-append head tail) (join head tail)) ctx done)) next)
                  (if (if nesting nil (mx-splice (cdr form)))
                    (bf-eval (mx-unary-form (cdr form)) env ctx
                      (bf-then (fn (values done)
                        (if (if (mx-pair values) (id (cdr values) nil) nil)
                          (bf-return (car values) ctx done) (err 'splice-tail-requires-one-item))) finish-tail))
                    (bf-bq (cdr form) nesting env ctx finish-tail)))) k)
              (if splice (bf-eval (mx-unary-form op) env ctx finish-head)
                (bf-bq op nesting env ctx finish-head))))))
    (bf-return form ctx k)))
```

This example runs with the other compiler and runtime components loaded.

```rbel example
(car (bf-task 'resume 'state 'eval '(form)))
=>
resume
```
