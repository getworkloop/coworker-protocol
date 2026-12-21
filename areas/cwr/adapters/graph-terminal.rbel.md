# Coworker commands

The CWR CLI can duplicate Assistant as Builder, change Builder’s settings,
and list the coworkers on a saved graph. Use a single command to inspect
the graph or [run a request file](../../../coworkers/cwr/README.md#run-a-file-of-rbel-requests)
to repeat several steps in order.

The CLI and the connected test client check the same file before either
makes a change. The project supplies the CLI session. The connection
identifies the member for the test client.

## Format the roster

Each entry pairs a coworker’s reference with the actions it offers.
For a coworker with no actions, the CLI prints an empty array in JSON
and `nil` in plain text.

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

In `--default builder/alternate`, the value names an integration.
The CLI turns it into an RBel symbol for CWR. The values of
`--instructions` and `--model` stay as text.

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

A caller who can read Builder’s declaration can inspect all its integrations
with `show-coworker builder`. The CLI shows `null` for each integration
setting the coworker leaves unspecified.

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

In `(duplicate-coworker (from assistant) (name builder))`, the first
word names the operation. Each pair that follows names a field and gives
its value. The reader treats these forms as data, so field order can
change without changing which coworker gets copied.

### Check coworker names

The [connected host](../../../projects/teamworkloop/io.ts) accepts
`builder` as a new name and rejects `Builder`. The source in `from` can
include uppercase letters and a path such as `office/assistant`. The reader
checks both fields locally so both clients accept the same names.

```rbel code
(def valid-reference? (value key)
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

The reader rejects instructions made up entirely of whitespace. It uses
the same Unicode code points as JavaScript’s `trim()` on the host.
If the instructions contain any other character, the reader keeps the
whole string, including indentation and line breaks.

```rbel code
(def nonblank? (text)
  (any? text (function (c)
    (not (contains? '("9" "10" "11" "12" "13" "32" "160" "5760" "8192" "8193" "8194"
                      "8195" "8196" "8197" "8198" "8199" "8200" "8201" "8202" "8232"
                      "8233" "8239" "8287" "12288" "65279")
                    (rbel/integer/to-text (rbel/char-codepoint c)))))))
```

### Check the fields for each operation

The reader checks each field’s type first. For example, the default
integration is a symbol such as `builder/alternate`, while the model
is a string such as `"C"`.

```rbel code
(def valid-field? (field)
  (and (list? field) (= (length field) 2)
       (let (key value) field
         (and value (if (contains? '(name from) key) (valid-reference? value key)
                        (identical? key 'default) (and (symbol? value) (nonblank? (symbol-to-text value)))
                        (contains? '(instructions model) key) (and (string? value) (nonblank? value)))))))
```

The operation determines which fields belong together. Each field can
appear only once. The [connected host](../../../projects/teamworkloop/chat.rbel.md#duplicate-a-coworker-in-rbel)
uses the same check on the form inside a request.

| Operation | Fields |
| --- | --- |
| `list-coworkers` | None |
| `duplicate-coworker` | `from` and `name` |
| `edit-coworker` | `name` and at least one of `instructions`, `model`, or `default` |

```rbel code
(define-function check--request (form)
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
(export check--request)

(define-function read-requests (source)
  (or (map (bel/readall (list source)) check--request) (error 'empty-graph-file)))
(export read-requests)
```

Changing `builder` to `Builder` makes the request invalid. In the second
example, `safe` returns `nil` when the reader raises an error.

```rbel example=read-coworker-requests
(graph-terminal/read-requests "(duplicate-coworker (from assistant) (name builder))")
=> ((duplicate-coworker (from assistant) (name builder)))

(safe (graph-terminal/read-requests "(duplicate-coworker (from assistant) (name Builder))"))
=> nil
```

## Run the file in one session

Once every request passes those checks, the CLI opens the graph and
runs the requests in order. CWR checks the current graph at each step.
If Builder already exists, for example, duplication fails and the CLI
skips the remaining requests. Earlier successful writes stay committed.

```rbel code
(def execute--request ((op . fields) session)
  (if (identical? op 'list-coworkers)
      (prepend (map (cwr/list--coworkers session) json-member) 'array)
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
    (prepend (map requests (function (request) (execute--request request session))) 'array)))
(export run-file)
```

Run [builder.rbel](../../../projects/runtime-coworkers/builder.rbel) with
the [CLI walkthrough](../../../coworkers/cwr/README.md#run-a-file-of-rbel-requests).
The first two replies identify Builder. The final roster shows which
actions Builder copied from Assistant.
