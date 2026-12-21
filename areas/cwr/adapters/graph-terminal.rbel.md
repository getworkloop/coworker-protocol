# Inspect and change a saved roster

A trusted project supplies the caller's session. The CLI opens the saved
graph from its pack and local log for each command or request file.

## Format the roster

Each JSON entry gives the coworker’s reference and action names.
In plain text, the CLI prints a list for each coworker and uses `nil`
for an empty action list.

```rbel code
(namespace graph-terminal)
(define-function json-member ((name actions))
  (list 'object (list "ref" (symbol-to-text name))
                (list "actions" (prepend (map actions symbol-to-text) 'array))))

(define-function list-text (items)
  (if items
      (append "(" (first items)
        (apply append (map (rest items) (function (item) (append " " item)))) ")")
      "nil"))

(define-function text-member ((name actions))
  (list-text (list (symbol-to-text name) (list-text (map actions symbol-to-text)))))
```

## Read edit flags

Each flag takes one value. The default integration is a symbol.
Instructions and model names stay as text.

```rbel code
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
```

## Show a coworker’s settings

Read the declaration through the caller’s session. Include every integration
and use `null` for missing instructions or model choices.

```rbel code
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
```

## Run one CLI command

Listing returns the roster. Showing a coworker returns its settings.
Duplicating or editing a coworker returns its reference.

```rbel code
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

The CLI and the connected test client share a reader. Both check the
whole file before sending any requests.

### Check coworker names

The [desktop-v2 host](../../../projects/teamworkloop/io.ts) accepts a wider
range of characters in `from` than in `name`. Apply the same rules locally
so a file that creates Builder works in either client.

```rbel code
(define-function valid-ref? (key value)
  (and (symbol? value)
       (let text (symbol-to-text value)
         (if (identical? key 'name)
             (and (<= (length text) 64) (contains? "abcdefghijklmnopqrstuvwxyz" (first text))
                  (all? text (function (c) (contains? "abcdefghijklmnopqrstuvwxyz0123456789_-" c))))
             (and text (<= (length text) 128)
                  (all? text (function (c)
                    (contains? "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_./-" c))))))))
```

### Check for blank values

The host uses JavaScript’s `trim()` to check for blank values. These code
points include the Unicode spaces and line separators it removes.
The reader preserves the original text when it contains a nonspace character.

```rbel code
(define-function nonblank? (text)
  (any? text (function (c)
    (not (contains? '("9" "10" "11" "12" "13" "32" "160" "5760" "8192" "8193" "8194"
                      "8195" "8196" "8197" "8198" "8199" "8200" "8201" "8202" "8232"
                      "8233" "8239" "8287" "12288" "65279")
                    (rbel/integer/to-text (rbel/char-codepoint c)))))))
```

### Check the fields for each operation

Each field pairs a name with a literal value. Listing takes no fields,
duplication needs `name` and `from`, and editing needs `name` and at least
one change. A field may appear only once per request.

```rbel code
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
```

## Run the file in one session

The CLI executes requests in order and returns one reply per request.
If an operation fails, execution stops and earlier successful writes
stay committed.

```rbel code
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
