# Coworker requests over desktop-v2

The [connected test client](test_coworkers.py) runs the same
[Builder file](../runtime-coworkers/builder.rbel) as the CWR CLI.
It uses the [CLI reader](../../areas/cwr/adapters/graph-terminal.rbel.md#read-a-file-of-graph-requests)
to check every request before sending the first one.

## Put the fields in the order the host expects

In the RBel file, `from` and `name` can appear in either order.
The host expects the new name first and the source second. For an edit,
the settings take the source’s place. The client adds a request ID to
each write and sends `list-coworkers` as a plain line.

```rbel code
(namespace nil)
(require "~@/areas/cwr/adapters/graph-terminal.rbel.md")

(define-function create--frame ((op . fields))
  (if (identical? op 'list-coworkers) '("list-coworkers")
      (list (symbol-to-text op) (symbol-to-text (record/get fields 'name))
        (if (identical? op 'duplicate-coworker) (symbol-to-text (record/get fields 'from))
            (map (record/without fields 'name)
              (function ((key value))
                (list (symbol-to-text key)
                      (if (identical? key 'default) (symbol-to-text value) value))))))))
```

The adapter keeps the destination and source in the same positions
when the author reverses the fields.

```rbel example=duplicate-frame
(create--frame '(duplicate-coworker (from assistant) (name builder)))
=> ("duplicate-coworker" "builder" "assistant")

(create--frame '(duplicate-coworker (name builder) (from assistant)))
=> ("duplicate-coworker" "builder" "assistant")
```

## Preserve line endings

A bare carriage return inside a comment leaves the rest of the line
commented out. Converting it to a newline could turn an example into a
write. The client sends the whole file as one [RBel text value](store_wire.py).
The reader returns one list of requests in file order. Only the desktop
client turns the edit settings into a JSON object.

```rbel code
(let source (rbel/capability "read-value" (rbel/read-line rbel/stdin))
  (let frames (map (graph-terminal/read-requests source) create--frame)
    (rbel/write-text (rbel/capability "write-call" (prepend frames "requests"))
                     rbel/stdout)))
```

The [two-graph test](../../coworkers/cwr/README.md#run-a-file-of-rbel-requests)
compares replies in order, restarts both graphs, and checks that Builder
kept its new instructions while Assistant kept its original settings.
