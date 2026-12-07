# Taking work from the evaluator queue

The evaluator takes the oldest waiting task and advances the queue before running it.

```rbel code
; The ready queue belongs to this evaluation. A saved continuation retains its
; immutable frame chain and dynamic scope; a later caller supplies the queue.
; Its front is in dequeue order, and its back is kept in reverse order.
(def bf-run (task)
  (do (bw-invalidate (mx-second task))
      (bc-run task (join nil nil))))

(def bc-dequeue (queue)
  (if (car queue)
    (let task (car (car queue))
      (do (xar queue (cdr (car queue))) task))
    (do (xar queue (mx-reverse (cdr queue) nil))
        (xdr queue nil)
        (bc-dequeue queue))))

(def bc-run (task queue)
  (let k (car task)
    (let ctx (mx-second task)
      (let op (mx-third task)
        (if (id op 'failed)
            ; Captured frames may retain the queue after this evaluation ends.
            ; Release its abandoned tasks before propagating the original error.
            (do (xar queue nil) (xdr queue nil) (err (cdr (cdr (cdr task)))))
            (if (id op 'return) (id k nil) nil)
            (if (if (car queue) t (cdr queue)) (bc-run (bc-dequeue queue) queue)
              (cdr (cdr (cdr task))))
            (let next (try (bf-step task queue)
                        (catch problem
                          (bf-task (if (id op 'return) (cdr k) k) ctx 'fault problem)))
              (if (if (car queue) t (cdr queue))
                (bc-schedule next queue)
                (bc-run next queue))))))))

(def bc-schedule (task queue)
  (if (id (mx-third task) 'failed) (bc-run task queue)
      (if (id (car task) nil) (id (mx-third task) 'return) nil)
        (bc-run (bc-dequeue queue) queue)
      (cdr (mx-assoc 'lock (mx-third (mx-second task)))) (bc-run task queue)
      (do (xdr queue (join task (cdr queue)))
          (bc-run (bc-dequeue queue) queue))))

(def bc-context (ctx bindings)
  (join (car ctx) (join (mx-second ctx) (join bindings (cdr (cdr (cdr ctx)))))))

(def bf-control (op args env ctx k queue)
  (if (id op 'thread)
        (let form (mx-unary-form (join op args))
          (do (xar queue (join (bf-eval form env (bc-context ctx nil) nil) (car queue)))
              (bf-return nil ctx k)))
      (id op 'ccc)
        ; PG evaluates a call with the literal continuation as its operand.
        ; This also gives a macro callee the original literal as syntax.
        (let callee (mx-unary-form (join op args))
          (bf-eval (mx-list callee (mx-list 'lit 'cont (car (car (car ctx))) k ctx)) env ctx k))
      (id op 'after)
        (if (mx-count-is args '(t t))
          (bf-eval (car args) env ctx (join (mx-list 'protect (mx-second args) env ctx) k))
          (err 'invalid-after))
      (id op 'dyn) (bc-dynamic args env ctx k)
      (id op 'try) (bc-try args env ctx k)
      (err 'invalid-control-form)))

(def bc-dynamic (args env ctx k)
  (if (mx-count-is args '(t t t))
    (let name (car args)
      (if (bw-bindable name ctx)
        (bf-eval (mx-second args) env ctx
          (bf-then (fn (value rest)
                     (let cell (join name value)
                       (bf-eval (mx-third args) env (bc-context ctx (join cell (mx-third ctx)))
                         (join (mx-list 'binding cell) rest)))) k))
        (err 'cannot-bind)))
    (err 'invalid-dyn)))

(def bc-try (args env ctx k)
  (let handler (mx-second args)
    (if (if (mx-count-is args '(t t))
          (if (mx-count-is handler '(t t t))
            (if (id (car handler) 'catch) (bw-bindable (mx-second handler) ctx) nil) nil) nil)
      (bf-eval (car args) env ctx
        (join (mx-list 'catch (mx-second handler) (mx-third handler) env ctx) k))
      (err 'invalid-try))))

(def bf-resume-control (frame value ctx k queue)
  (let op (car frame)
    (if (id op 'protect)
          (let clean-ctx (bc-context (mx-fourth frame) (mx-third ctx))
            (bf-eval (mx-second frame) (mx-third frame) clean-ctx
              (bf-then (fn (ignored rest) (bf-return value ctx rest)) k)))
        (id op 'binding) (bf-return value (bc-context ctx (cdr (mx-third ctx))) k)
        (id op 'catch) (bf-return value ctx k)
        (id op 'reraise) (bc-raise (mx-second frame) ctx k)
        (err 'invalid-control-frame))))

; Exiting an extent runs its cleanups from inside out. Keep the original
; frame objects so a second jump during cleanup can recognize a shared
; protection. Dynamic cells also survive by identity; an exited binding is
; visible until its own frame is popped.
(def bc-exited (stack target out)
  (if stack
    (let frame (car stack)
      (bc-exited (cdr stack) target
        (if (if (mx-member (car frame) '(protect binding))
                 (id (mx-member frame target) nil) nil)
          (join frame out) out)))
    out))

(def bc-reenter (exited stack ctx value)
  (if exited
    (let frame (car exited)
      (bc-reenter (cdr exited) (join frame stack)
        (if (id (car frame) 'binding)
          (bc-context ctx (join (mx-second frame) (mx-third ctx))) ctx) value))
    (bf-return value ctx stack)))

(def bf-invoke-cont (function args ctx k queue)
  (if (mx-count-is args '(t))
    (if (if (mx-count-is (cdr (cdr function)) '(t t t))
              (id (mx-third function) (car (car (car ctx)))) nil)
      (let target (mx-fourth function)
        (bc-reenter (bc-exited k target nil) target (mx-fifth function) (car args)))
      (err 'invalid-continuation))
    (err 'continuation-arity)))

(def bf-step-control (op payload ctx k queue)
  (if (id op 'fault)
    (let handler (if (mx-assoc 'err (mx-third ctx)) (bc-first-handler k) nil)
      ; A Bel error handler can return a replacement for the failed operation.
      ; A nearer rbel catch instead exits the try body, running its cleanups.
      (if (if handler (id (car handler) 'binding) nil)
        (bf-call (cdr (mx-second handler)) (mx-list payload) nil ctx k)
        (bc-raise payload ctx k)))
    (err 'invalid-machine-operation)))

(def bc-first-handler (k)
  (if k
    (let frame (car k)
      (if (id (car frame) 'catch) frame
          (if (id (car frame) 'binding) (id (car (mx-second frame)) 'err) nil) frame
          (bc-first-handler (cdr k)))) nil))

(def bc-raise (problem ctx k)
  (if k
    (let frame (car k)
      (let rest (cdr k)
        (if (id (car frame) 'catch)
              (bf-eval (mx-third frame) (join (join (mx-second frame) problem) (mx-fourth frame))
                (bc-context (mx-fifth frame) (mx-third ctx)) rest)
            (id (car frame) 'protect)
              (bf-eval (mx-second frame) (mx-third frame)
                (bc-context (mx-fourth frame) (mx-third ctx)) (join (mx-list 'reraise problem) rest))
            (id (car frame) 'binding)
              (bc-raise problem (bc-context ctx (cdr (mx-third ctx))) rest)
            (bc-raise problem ctx rest))))
    (bf-task nil ctx 'failed problem)))
```

This example runs with the other compiler and runtime components loaded.

```rbel example
(bc-dequeue (join '(first second) nil))
=>
first
```
