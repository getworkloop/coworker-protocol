# Building an evaluator task

A task stores the continuation and context ahead of the operation and its payload.

```rbel code
; One task carries its continuation, dynamic context and next instruction.
; Ordinary frames hold compiled callbacks. All values needed by a callback
; (including earlier argument values) live in its lexical closure on the heap.
; The frame list is persistent: resuming the same list twice is safe.
(def bf-task (k ctx op payload) (join k (join ctx (join op payload))))
(def bf-then (callback k) (join (join 'then callback) k))
(def bf-eval (form env ctx k) (bf-task k ctx 'eval (join form env)))
(def bf-call (function args env ctx k) (bf-task k ctx 'call (join function (join args env))))
(def bf-return (value ctx k) (bf-task k ctx 'return value))
(def bf-run-eval (form env ctx) (bf-run (bf-eval form env ctx nil)))
(def bf-run-call (function args env ctx) (bf-run (bf-call function args env ctx nil)))
(def bw-repl-eval (source)
  (try
    (let ctx (car (bw-instance))
      (let evaluate (mx-lookup 'evaluate-text nil ctx t)
        (join t (bf-run-call evaluate (mx-list source) nil ctx))))
    (catch problem (join nil problem))))

(def bf-step (task machine)
  (let k (car task)
    (let ctx (mx-second task)
      (let op (mx-third task)
        (let payload (cdr (cdr (cdr task)))
          (if (id op 'eval) (bf-evaluate (car payload) (cdr payload) ctx k machine)
              (id op 'call) (bf-apply (car payload) (mx-second payload) (cdr (cdr payload)) ctx k machine)
              (id op 'return)
                (let frame (car k)
                  (if (id (car frame) 'then) ((cdr frame) payload (cdr k))
                    (bf-resume-control frame payload ctx (cdr k) machine)))
              (bf-step-control op payload ctx k machine)))))))

(def bf-atom (x env ctx)
  (if (id x nil) nil (id x t) t (id x 'o) 'o (id x 'apply) 'apply
      (id (type x) 'symbol) (mx-lookup x env ctx t) x))
(def bf-evaluate (form env ctx k machine)
  (if (mx-pair form)
    (if (mx-uvar form ctx) (bf-return (mx-lookup form env ctx t) ctx k)
        (id (car form) 'lit) (bf-return form ctx k)
        (if (id (type (car form)) 'char) (mx-string form) nil) (bf-return form ctx k)
        (bf-expression (car form) (cdr form) env ctx k machine))
    (bf-return (bf-atom form env ctx) ctx k)))

(def bf-expression (op args env ctx k machine)
  (if (id op 'if) (bf-if args env ctx k)
      (id op 'quote) (bf-return (mx-unary-form (join op args)) ctx k)
      (id op 'where)
        (if (if (mx-pair args) (if (cdr args) (id (cdr (cdr args)) nil) t) nil)
          (bf-place (car args) (mx-second args) env ctx k) (err 'invalid-where))
      (mx-member op '(dyn after ccc thread)) (bf-control op args env ctx k machine)
      (let bound (if (id (type op) 'symbol) (mx-op-binding op env ctx) nil)
        (if bound (bf-invoke (cdr bound) args env ctx k)
            (id op 'fn) (bf-return (mx-closure (car args) (cdr args) env) ctx k)
            (id op 'macro)
              (bf-return (mx-list 'lit 'mac (mx-closure (car args) (cdr args) env)) ctx k)
            (id op 'do) (bf-sequence args env ctx k)
            (id op 'let)
              (bf-eval (mx-second args) env ctx
                (bf-then (fn (value rest)
                  (bf-bind-one (car args) value env ctx
                    (bf-then (fn (bindings outer)
                      (bf-sequence (cdr (cdr args)) bindings ctx outer)) rest))) k))
            (mx-member op '(def mac))
              (let closure (mx-closure (mx-second args) (cdr (cdr args)) env)
                (bf-return (bw-define (car args)
                  (if (id op 'def) closure (mx-list 'lit 'mac closure)) ctx) ctx k))
            (id op 'set) (bf-set args env ctx k)
            (id op 'bquote) (bf-bq (mx-unary-form (join op args)) nil env ctx k)
            (id op 'try) (bf-control op args env ctx k machine)
            (bf-eval op env ctx (bf-then (fn (callee rest)
              (bf-invoke callee args env ctx rest)) k))))))

(def bf-sequence (forms env ctx k)
  (if forms
    (if (cdr forms)
      (bf-eval (car forms) env ctx (bf-then (fn (value rest)
        (bf-sequence (cdr forms) env ctx rest)) k))
      (bf-eval (car forms) env ctx k))
    (bf-return nil ctx k)))
(def bf-if (forms env ctx k)
  (if forms
    (if (cdr forms)
      (bf-eval (car forms) env ctx (bf-then (fn (test rest)
        (if test (bf-eval (mx-second forms) env ctx rest)
          (bf-if (cdr (cdr forms)) env ctx rest))) k))
      (bf-eval (car forms) env ctx k))
    (bf-return nil ctx k)))

(def bf-invoke (function args env ctx k)
  (if (mx-tag function 'mac)
    (bf-expand function args env ctx (bf-then (fn (expansion rest)
      (bf-eval expansion env ctx rest)) k))
    (bf-arguments function args env ctx nil k t)))
(def bf-expand (function args env ctx k)
  (let template (mx-assoc function (car (mx-fourth ctx)))
    (let inner (if template
      (mx-list (car ctx) (mx-second ctx) (mx-third ctx) (mx-fourth ctx) (cdr template)) ctx)
      (bf-call (mx-third function) args env inner k))))

(def bf-values (forms env ctx out k) (bf-arguments nil forms env ctx out k nil))
(def bf-arguments (function forms env ctx out k calling)
  (if (mx-pair forms)
    (let form (car forms)
      ; A returning error handler supplies the value of the failed operand.
      ; Keep its pending application even for a bare, possibly unbound name.
      (if (if (mx-third ctx) (mx-assoc 'err (mx-third ctx)) nil)
            (bf-operand function forms env ctx out k calling)
          (mx-pair form)
            (if (if (id (car form) 'quote) (id (mx-uvar form ctx) nil) nil)
              (bf-arguments function (cdr forms) env ctx (join (mx-unary-form form) out) k calling)
              (bf-operand function forms env ctx out k calling))
          (bf-arguments function (cdr forms) env ctx (join (bf-atom form env ctx) out) k calling)))
    (if forms (err 'invalid-call)
      (let args (mx-reverse out nil)
        (if calling (bf-call function args env ctx k) (bf-return args ctx k))))))
(def bf-operand (function forms env ctx out k calling)
  (bf-eval (car forms) env ctx (bf-then (fn (value rest)
    (bf-arguments function (cdr forms) env ctx (join value out) rest calling)) k)))

(def bf-apply (function args env ctx k machine)
  (if (id function 'apply) (bf-apply-list args env ctx k)
      (mx-tag function 'clo)
        (let fast (bf-fast function args env ctx k machine)
          (if fast fast (bf-bind (mx-fourth function) args (mx-third function) ctx k t (mx-fifth function))))
      (mx-tag function 'prim)
        (let name (mx-third function)
          (if (id name 'apply) (bf-apply-list args env ctx k)
              (id name 'mx-bquote)
                (bf-bq (mx-unary-form (join name args)) nil env ctx
                  (bf-then (fn (value rest) (bf-return (mx-list 'quote value) ctx rest)) k))
              (bf-return (mx-prim name args env ctx t) ctx k)))
      (mx-tag function 'mac)
        (bf-expand function (mx-quotes args) env ctx
          (bf-then (fn (expansion rest) (bf-eval expansion env ctx rest)) k))
      (mx-tag function 'cont) (bf-invoke-cont function args ctx k machine)
      (bf-virtual function args env ctx
        (bf-then (fn (expansion rest) (bf-eval expansion env ctx rest)) k))))
(def bf-apply-list (args env ctx k)
  (if args (bf-call (car args) (if (cdr args) (mx-apply-args (cdr args) nil) nil) env ctx k)
    (err 'invalid-apply-arguments)))
(def bf-virtual (function args env ctx k)
  (if (if (mx-pair function) (id (car function) 'lit) nil)
    (let table (mx-binding 'virfns env ctx)
      (let entry (if table (mx-assoc (mx-second function) (cdr table)) nil)
        (if entry (bf-call (cdr entry) (mx-list function (mx-quotes args)) env ctx k)
          (err 'not-callable)))) (err 'not-callable)))

; Destructuring continues across typed predicates and optional defaults. The
; common fixed/dotted-symbol path can bind directly without evaluating Bel.
(def bf-extend (params args env ctx k) (bf-bind params args env ctx k nil nil))
(def bf-bind-one (param arg env ctx k)
  (if (if (mx-pair param) (id (car param) 'o) nil)
    (bf-extend (mx-second (mx-spec param)) arg env ctx k)
    (bf-extend param arg env ctx k)))
(def bf-bound (env ctx k entering body)
  (if entering (bf-eval body env ctx k) (bf-return env ctx k)))
(def bf-bind (params args env ctx k entering body)
  (if (id params nil)
        (if args (err 'too-many-arguments) (bf-bound env ctx k entering body))
      (id (type params) 'symbol)
        (if (mx-member params '(t o apply)) (err 'literal-parameter)
          (bf-bound (join (join params args) env) ctx k entering body))
      (mx-uvar params ctx) (bf-bound (join (join params args) env) ctx k entering body)
      (mx-pair params)
        (if (id (car params) 't)
          (let spec (mx-spec params)
            (bf-eval (mx-list (mx-third spec) (mx-list 'quote args)) env ctx
              (bf-then (fn (valid rest)
                (if valid (bf-bind (mx-second spec) args env ctx rest entering body)
                  (err 'parameter-type))) k)))
          (mx-member (car params) '(lit o)) (err 'literal-parameter)
          (mx-pair args)
            (let name (car params)
              (if (if (id (type name) 'symbol) (if name (id (mx-member name '(t o apply)) nil) nil) nil)
                (bf-bind (cdr params) (cdr args) (join (join name (car args)) env) ctx k entering body)
                (bf-bind-one name (car args) env ctx (bf-then (fn (bindings rest)
                  (bf-bind (cdr params) (cdr args) bindings ctx rest entering body)) k))))
          (if (if args nil (if (mx-pair (car params)) (id (car (car params)) 'o) nil))
            (let spec (mx-spec (car params))
              (bf-eval (mx-third spec) env ctx
                (bf-then (fn (value rest)
                  (bf-extend (mx-second spec) value env ctx
                    (bf-then (fn (bindings outer)
                      (bf-bind (cdr params) nil bindings ctx outer entering body)) rest))) k)))
            (err 'missing-or-improper-arguments)))
      (err 'invalid-parameters)))

; Root the symbols read by compiled guest bodies in this world's literal pool.
(def bw-live-symbols () '(car cdr type id join if quote lit prim mac where dyn after ccc thread bquote eval call return clo))
```

This example runs with the other compiler and runtime components loaded.

```rbel example
(bf-task 'next 'state 'eval '(form))
=>
(next state eval form)
```
