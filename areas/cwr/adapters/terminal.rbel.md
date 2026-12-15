# Terminal communication adapter

The host opens a session for the person at the terminal. Only declared
action inputs come from flags. Use the contract's field order even when
the caller supplies flags in a different order.

```rbel code=arguments
(namespace terminal)
(load "~cwr")
(load "~adapters/software.rbel.md")

(def parse-value (kind text)
  (if (= kind '(string)) text
      (= kind '(integer))
        (let digits (if (id (car text) \-) (cdr text) text)
          (unless (and digits (all digit digits)) (err 'expected-integer))
          (let value (read (list digits))
            (unless (int value) (err 'expected-integer))
            (if (id (car text) \-) (- 0 value) value)))
      (err 'unsupported-terminal-type)))

(def options (fields args seen)
  (if (no args) seen
      (no (cdr args)) (err (append "missing-flag-value: " (car args)))
      (let (flag value . rest) args
        (let field (find (fn (f) (= flag (append "--" (nom (car f))))) fields)
          (unless field (err (append "unknown-flag: " flag)))
          (when (get (car field) seen) (err (append "duplicate-flag: " flag)))
          (options fields rest
            (cons (list (car field) (parse-value (cadr field) value)) seen))))))

(def input (fields args)
  (let values (options fields args nil)
    (map (keep (fn (field)
                 (or (get (car field) values)
                     (and (mem '(required) (cddr field)) (err (append "missing-required-flag: --" (nom (car field)))))))
               fields)
         (fn (field) (get (car field) values)))))
(export input)
```

Each process submits one request to a fresh graph. Only pending work
reaches the selected executor. CWR records denied and invalid requests too.

```rbel code=dispatch
(def invoke (session target action input)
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
```

## Discover actions

Use the same capability test as action admission. The terminal needs
read access to retrieve the outcome. Help never submits a request.

```rbel code=discovery
(def actions (session)
  (let (actor graph) (cwr/resolve--session session)
    (let grants (cwr/get--session-grants session)
      (and (cwr/action-permitted? graph actor 'read-resource grants)
           (keep (fn (((target action) contract))
                   (and (cwr/action-permitted? graph actor (record/get contract 'capability) grants)
                        (let route (cwr/select--action-integration (car graph) target action nil)
                          (record/get (record/get (car graph) 'action_handlers)
                                      (list target route action)))))
                 (record/get (car graph) 'actions))))))

(def matches (path entry)
  (let ((target action) contract) entry
    (and (or (no path) (= (nom target) (car path)))
         (or (no (cdr path)) (= (nom action) (cadr path))))))

(def required (field)
  (if (mem '(required) (cddr field)) t nil))

(def flag (field)
  (let flag (append "--" (nom (car field)) " <" (nom (car (cadr field))) ">")
    (if (required field) flag (append "[" flag "]"))))

(def line (text)
  (rbel/write-text text rbel/stdout)
  (rbel/write-text (list \lf) rbel/stdout))

(def quote-text (text)
  (if (and text (all (fn (c) (mem c "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_./-")) text))
      text
      (append "'" (apply append (map text (fn (c)
        (if (id c (car "'")) "'\\''" (list c))))) "'")))

(def show (((target action) contract) detail)
  (withs (name (append "cwr " (nom target) " " (nom action))
          fields (record/get contract 'input))
    (line
      (append name (apply append (map fields (fn (f) (append " " (flag f)))))))
    (when (record/get contract 'description)
      (line (append "  " (record/get contract 'description))))
    (when (and detail (all (fn (f) (record/get (cddr f) 'example)) fields))
      (line
        (append "Example: " name
          (apply append (map fields (fn (f)
            (append " --" (nom (car f)) " " (quote-text (record/get (cddr f) 'example)))))))))))

(def json-field (field)
  (list 'object (list "name" (nom (car field)))
                (list "type" (nom (car (cadr field))))
                (list "required" (or (required field) 'false))
                (list "example" (or (record/get (cddr field) 'example) 'null))))

(def json-action (((target action) contract))
  (list 'object (list "coworker" (nom target)) (list "action" (nom action))
        (list "description" (or (record/get contract 'description) 'null))
        (list "input" (cons 'array (map (record/get contract 'input) json-field)))))

(def show-help (entries path json)
  (when (and path (no entries)) (err "unknown-coworker-or-action: try cwr --help"))
  (if json
      (line (rbel/json (list 'encode (cons 'array (map entries json-action)))))
      (do (line "Usage: cwr [--json] COWORKER ACTION [--field value ...]")
          (unless entries (line "No actions available."))
          (map entries (fn (entry) (show entry (cdr path))))
          (unless (cdr path) (line "Use cwr COWORKER [ACTION] --help for details."))))
  "ok")
(export line)
```

## Run a command

Only a leading --json selects machine output. A value such as --help
after an input flag is still data. Keep permission checks ahead of parsing
so an unavailable action cannot reveal its fields through errors.

```rbel code=command
(def json-result (result)
  (rbel/json (list 'encode
    (cons 'object (map result (fn ((key value))
      (list (nom key) (if (int value) (std/json/writer/integer value) value))))))))

(def run (session entries args json)
  (unless (cdr args) (err "Usage: cwr [--json] COWORKER ACTION [--field value ...] or cwr --help"))
  (unless entries (err "unknown-coworker-or-action or permission-denied: try cwr --help"))
  (let ((target action) contract) (car entries)
    (withs (input (input (record/get contract 'input) (cddr args))
            outcome (invoke session target action input)
            result (record/get outcome 'result))
      (unless (= 200 (record/get outcome 'status_code))
        (err (append (nom (record/get result 'reason)) ": try cwr "
                     (nom target) " " (nom action) " --help")))
      (line (if json (json-result result) (prs result)))
      (if (= 0 (record/get result 'exit_code 0)) "ok" "failed"))))

(set extra nil)
(def main (session argv)
  (withs (json (= (car argv) "--json")
          args (if json (cdr argv) argv)
          help (and (<= (len args) 3) (= (car (rev args)) "--help"))
          path (if help (rev (cdr (rev args))) args)
          entries (keep (fn (entry) (matches path entry)) (append (and session (actions session)) extra)))
    (if help (show-help entries path json)
        (run session entries args json))))
(export extra)
(export main)
```
