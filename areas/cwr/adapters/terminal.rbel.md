# Terminal communication adapter

The host opens a session for the person at the terminal. Only declared
action inputs come from flags. Use the contract's field order even when
the caller supplies flags in a different order.

```rbel code=arguments
(namespace nil)
(load "~cwr")
(load "~adapters/software.rbel.md")

(def terminal/value (kind text)
  (if (= kind '(string)) text
      (= kind '(integer))
        (let digits (if (id (car text) \-) (cdr text) text)
          (unless (and digits (all digit digits)) (err 'expected-integer))
          (let value (read (list digits))
            (unless (int value) (err 'expected-integer))
            (if (id (car text) \-) (- 0 value) value)))
      (err 'unsupported-terminal-type)))

(def terminal/options (fields args seen)
  (if (no args) seen
      (no (cdr args)) (err 'missing-flag-value)
      (let (flag value . rest) args
        (let field (find (fn (f) (= flag (append "--" (nom (car f))))) fields)
          (unless field (err 'unknown-flag))
          (when (get (car field) seen) (err 'duplicate-flag))
          (terminal/options fields rest
            (cons (list (car field) (terminal/value (cadr field) value)) seen))))))

(def terminal/input (fields args)
  (let values (terminal/options fields args nil)
    (map (keep (fn (field)
                 (or (get (car field) values)
                     (and (mem '(required) (cddr field)) (err 'missing-required-flag))))
               fields)
         (fn (field) (get (car field) values)))))
```

Each process submits one request to a fresh graph. Only pending work
reaches the selected executor. CWR records denied and invalid requests too.

```rbel code=dispatch
(def terminal/invoke (session target action input)
  (withs (work (cwr/request--invocation session target action
                 (record/create 'request_id "terminal-1" 'input input)
                 (cwr/get--session-grants session))
          state (record/get (cwr/read--resource session work) 'state))
    (when (id state 'pending)
      (let (actor graph) (cwr/resolve--session session)
        (withs (fixture (car graph)
                route (record/get (record/get fixture 'bindings) target)
                grants (record/get (record/get fixture 'execution_grants) (list target route)))
          (cwr/run--invocation (cwr/open--session graph target route) work grants))))
    (cwr/read--resource session (cwr/await--outcome session work))))

(def terminal/request (session args)
  (unless (cdr args) (err "Usage: cwr COWORKER ACTION [--field value ...]"))
  (let (actor graph) (cwr/resolve--session session)
    (let entry (find (fn (((target action) contract))
                       (and (= (nom target) (car args)) (= (nom action) (cadr args))))
                     (record/get (car graph) 'actions))
      (unless entry (err 'unknown-coworker-or-action))
      (let ((target action) contract) entry
        (terminal/invoke session target action
          (terminal/input (record/get contract 'input) (cddr args)))))))

(def terminal/main (session args)
  (withs (outcome (terminal/request session args)
          result (record/get outcome 'result))
    (unless (= 200 (record/get outcome 'status_code)) (err (record/get result 'reason)))
    (rbel/write-text (append (prs result) (list \lf)) rbel/stdout)
    (if (= 0 (record/get result 'exit_code 0)) "ok" "failed")))
```
