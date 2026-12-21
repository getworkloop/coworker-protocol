# Inspect and change a saved roster

A trusted project supplies the caller's session. Pass arguments as data.
Each command opens the same graph from its pack and local log.

```rbel code
(namespace graph-terminal)
(define-function json-member ((name actions))
  (list 'object (list "ref" (symbol-to-text name))
                (list "actions" (prepend (map actions symbol-to-text) 'array))))

; Preserve the CLI's list spelling, including nil for an empty action list.
(define-function list-text (items)
  (if items
      (append "(" (first items)
        (apply append (map (rest items) (function (item) (append " " item)))) ")")
      "nil"))

(define-function text-member ((name actions))
  (list-text (list (symbol-to-text name) (list-text (map actions symbol-to-text)))))

(define-function edits (args)
  (let changes nil
    (while args
      (let (flag value . rest) args
        (unless value (error 'invalid-edit))
        (let field (if (= flag "--default") 'default_integration
                       (= flag "--model") 'model
                       (= flag "--instructions") 'instructions (error 'invalid-edit))
          (when (get field changes) (error 'invalid-edit))
          (bel/push (list field (if (identical? field 'default_integration)
                                   (text-to-symbol value) value)) changes))
        (set args rest)))
    changes))

(define-function describe (session name)
  (let worker (cwr/read--resource session name)
    (list 'object (list "ref" (symbol-to-text name))
      (list "default" (symbol-to-text (record/get worker 'default_integration)))
      (list "integrations" (bel/cons 'array
        (map (record/get worker 'integrations)
          (function ((route adapter mode))
            (list 'object (list "ref" (symbol-to-text route))
              (list "adapter" (symbol-to-text adapter))
              (list "instructions" (or (record/get (record/get worker 'integration_instructions) route) 'null))
              (list "model" (or (record/get (record/get (record/get worker 'integration_preferences) route) 'model) 'null))))))))))

(define-function run (args json)
  (if (= args '("list-coworkers"))
      (let roster (cwr/list--coworkers (project/graph-session))
        (if json (prepend (map roster json-member) 'array)
            (list-text (map roster text-member))))
      (and (= (length args) 2) (= (first args) "show-coworker") (second args))
      (let info (describe (project/graph-session) (text-to-symbol (second args)))
        (if json info (std/json/encode-tagged info)))
      (and (= (second args) "--name") (third args)
           (or (and (= (first args) "duplicate-coworker") (= (length args) 5)
                    (= (first (drop args 3)) "--from") (first (drop args 4)))
               (and (= (first args) "edit-coworker") (> (length args) 3))))
      (with (name (text-to-symbol (third args))
             result (if (= (first args) "duplicate-coworker")
                      (cwr/duplicate--coworker (project/graph-session) name (text-to-symbol (first (drop args 4))))
                      (cwr/edit--coworker (project/graph-session) name (edits (drop args 3)))))
        (if json (list 'object (list "ref" (symbol-to-text result))) (symbol-to-text result)))
      (error "expected list-coworkers, show-coworker NAME, duplicate-coworker --name NAME --from SOURCE or edit-coworker --name NAME with --default, --instructions or --model")))
(export run)
```

## Read a file of graph requests

Read the whole file as data and check its shape before opening the session.
Each request is a separate operation. An execution error stops the run and
leaves earlier successful operations committed.

```rbel code
; Match the desktop-v2 name and source rules for portable request files.
(define-function valid-ref? (key value)
  (and (symbol? value)
       (let text (symbol-to-text value)
         (if (identical? key 'name)
             (and (<= (length text) 64) (contains? "abcdefghijklmnopqrstuvwxyz" (first text))
                  (all? text (function (c) (contains? "abcdefghijklmnopqrstuvwxyz0123456789_-" c))))
             (and text (<= (length text) 128)
                  (all? text (function (c)
                    (contains? "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_./-" c))))))))

; JavaScript trim() also strips Unicode spaces and line separators.
(define-function nonblank? (text)
  (any? text (function (c)
    (not (contains? '("9" "10" "11" "12" "13" "32" "160" "5760" "8192" "8193" "8194"
                      "8195" "8196" "8197" "8198" "8199" "8200" "8201" "8202" "8232"
                      "8233" "8239" "8287" "12288" "65279")
                    (rbel/integer/to-text (rbel/char-codepoint c)))))))

(define-function valid-field? (field)
  (and (list? field) (= (length field) 2)
       (let (key value) field
         (and value (if (contains? '(name from) key) (valid-ref? key value)
                        (identical? key 'default) (and (symbol? value) (nonblank? (symbol-to-text value)))
                        (contains? '(instructions model) key) (and (string? value) (nonblank? value)))))))

(define-function check-request (form)
  (unless (and (list? form) form) (error 'invalid-graph-request))
  (let (op . fields) form
    (unless (contains? '(list-coworkers duplicate-coworker edit-coworker) op)
      (error 'unknown-graph-operation))
    (unless (and (all? fields valid-field?)
                 (not (duplicates (map fields first)))
                 (if (identical? op 'list-coworkers) (not fields)
                     (identical? op 'duplicate-coworker)
                     (and (= (length fields) 2) (get 'name fields) (get 'from fields))
                     (and (> (length fields) 1) (get 'name fields) (not (get 'from fields)))))
      (error 'invalid-graph-fields))
    form))

(define-function read-requests (source)
  (or (map (bel/readall (list source)) check-request) (error 'empty-graph-file)))
(export read-requests)

(define-function execute (session (op . fields))
  (if (identical? op 'list-coworkers)
      (bel/cons 'array (map (cwr/list--coworkers session) json-member))
      (let name (record/get fields 'name)
        (if (identical? op 'duplicate-coworker)
            (cwr/duplicate--coworker session name (record/get fields 'from))
            (cwr/edit--coworker session name
              (map (record/without fields 'name)
                (function ((key value))
                  (list (if (identical? key 'default) 'default_integration key) value)))))
        (list 'object (list "ref" (symbol-to-text name))))))

(define-function run-file (source)
  (with (requests (read-requests source)
         session (project/graph-session))
    (bel/cons 'array (map requests (function (request) (execute session request))))))
(export run-file)
```
