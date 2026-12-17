# Terminal communication adapter

The host opens a session for the person at the terminal. Only declared
action inputs come from flags. Use the contract's field order even when
the caller supplies flags in a different order.

```rbel code=arguments
(namespace terminal)
(require "~cwr")
(require "~adapters/software.rbel.md")

(def parse-value (kind text)
  (if (= kind '(string)) text
      (= kind '(integer))
        (let digits (if (identical? (first text) \-) (rest text) text)
          (unless (and digits (all? digits digit)) (error 'expected-integer))
          (let value (read (list digits))
            (unless (integer? value) (error 'expected-integer))
            (if (identical? (first text) \-) (- 0 value) value)))
      (error 'unsupported-terminal-type)))

(def options (fields args seen)
  (if (not args) seen
      (not (rest args)) (error (append "missing-flag-value: " (first args)))
      (let (flag value . rest) args
        (let field (find fields (fn (f) (= flag (append "--" (symbol-to-text (first f))))))
          (unless field (error (append "unknown-flag: " flag)))
          (when (get (first field) seen) (error (append "duplicate-flag: " flag)))
          (options fields rest
            (prepend seen (list (first field) (parse-value (second field) value))))))))

(def input (fields args)
  (let values (options fields args nil)
    (map (filter fields
               (fn (field)
                 (or (get (first field) values)
                     (and (contains? (drop field 2) '(required)) (error (append "missing-required-flag: --" (symbol-to-text (first field))))))))
         (fn (field) (get (first field) values)))))
```

Each process submits one request to a fresh graph. Only pending work
reaches the selected executor. CWR records denied and invalid requests too.

```rbel code=dispatch
(def invoke (session target action input)
  (withs (work (cwr/request--invocation session target action
                 (record/create 'request_id "terminal-1" 'input input)
                 (cwr/get--session-grants session))
          state (record/get (cwr/read--resource session work) 'state))
    (when (identical? state 'pending)
      (let (actor graph) (cwr/resolve--session session)
        (withs (fixture (first graph)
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
           (filter (record/get (first graph) 'actions)
                 (fn (((target action) contract))
                   (and (cwr/action-permitted? graph actor (record/get contract 'capability) grants)
                        (let route (cwr/select--action-integration (first graph) target action nil)
                          (record/get (record/get (first graph) 'action_handlers)
                                      (list target route action))))))))))

(def matches (path entry)
  (let ((target action) contract) entry
    (and (or (not path) (= (symbol-to-text target) (first path)))
         (or (not (rest path)) (= (symbol-to-text action) (second path))))))

(def required (field)
  (contains? (drop field 2) '(required)))

(def flag (field)
  (let flag (append "--" (symbol-to-text (first field)) " <" (symbol-to-text (first (second field))) ">")
    (if (required field) flag (append "[" flag "]"))))

(def line (text)
  (rbel/write-text text rbel/stdout)
  (rbel/write-text (list \lf) rbel/stdout))

(def quote-text (text)
  (if (and text (all? text (fn (c) (contains? "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_./-" c))))
      text
      (append "'" (apply append (map text (fn (c)
        (if (identical? c (first "'")) "'\\''" (list c))))) "'")))

(def show (((target action) contract) detail)
  (withs (name (append "cwr " (symbol-to-text target) " " (symbol-to-text action))
          fields (record/get contract 'input))
    (line
      (append name (apply append (map fields (fn (f) (append " " (flag f)))))))
    (when (record/get contract 'description)
      (line (append "  " (record/get contract 'description))))
    (when (and detail (all? fields (fn (f) (record/get (drop f 2) 'example))))
      (line
        (append "Example: " name
          (apply append (map fields (fn (f)
            (append " --" (symbol-to-text (first f)) " " (quote-text (record/get (drop f 2) 'example)))))))))))

(def json-field (field)
  (list 'object (list "name" (symbol-to-text (first field)))
                (list "type" (symbol-to-text (first (second field))))
                (list "required" (or (required field) 'false))
                (list "example" (or (record/get (drop field 2) 'example) 'null))))

(def json-action (((target action) contract))
  (list 'object (list "coworker" (symbol-to-text target)) (list "action" (symbol-to-text action))
        (list "description" (or (record/get contract 'description) 'null))
        (list "input" (prepend (map (record/get contract 'input) json-field) 'array))))

(def show-help (entries path json)
  (when (and path (not entries)) (error "unknown-coworker-or-action: try cwr --help"))
  (if json
      (line (rbel/json (list 'encode (prepend (map entries json-action) 'array))))
      (do (line "Usage: cwr [--json] COWORKER ACTION [--field value ...]")
          (unless entries (line "No actions available."))
          (map entries (fn (entry) (show entry (rest path))))
          (unless (rest path) (line "Use cwr COWORKER [ACTION] --help for details."))))
  "ok")
```

## Run a command

Only a leading --json selects machine output. A value such as --help
after an input flag is still data. Keep permission checks ahead of parsing
so an unavailable action cannot reveal its fields through errors.

```rbel code=command
(def json-result (result)
  (rbel/json (list 'encode
    (prepend (map result (fn ((key value))
      (list (symbol-to-text key) (if (integer? value) (std/json/writer/integer value) value)))) 'object))))

(def run (session entries args json)
  (unless (rest args) (error "Usage: cwr [--json] COWORKER ACTION [--field value ...] or cwr --help"))
  (unless entries (error "unknown-coworker-or-action or permission-denied: try cwr --help"))
  (let ((target action) contract) (first entries)
    (withs (input (input (record/get contract 'input) (drop args 2))
            outcome (invoke session target action input)
            result (record/get outcome 'result))
      (unless (= 200 (record/get outcome 'status_code))
        (error (append (symbol-to-text (record/get result 'reason)) ": try cwr "
                     (symbol-to-text target) " " (symbol-to-text action) " --help")))
      (line (if json (json-result result) (to-text result)))
      (if (= 0 (record/get result 'exit_code 0)) "ok" "failed"))))

(def main (session argv)
  (withs (json (= (first argv) "--json")
          args (if json (rest argv) argv)
          help (and (<= (length args) 3) (= (first (reverse args)) "--help"))
          path (if help (reverse (rest (reverse args))) args)
          entries (filter (actions session) (fn (entry) (matches path entry))))
    (if help (show-help entries path json)
        (run session entries args json))))
(export main)
```
