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

(def create--frame ((op . fields))
  (if (identical? op 'list-coworkers) '(array "list-coworkers")
      (list 'array (symbol-to-text op) (symbol-to-text (record/get fields 'name))
        (if (identical? op 'duplicate-coworker) (symbol-to-text (record/get fields 'from))
            (prepend
              (map (record/without fields 'name)
                (function ((key value))
                  (list (symbol-to-text key)
                        (if (identical? key 'default) (symbol-to-text value) value))))
              'object)))))
```

The adapter keeps the destination and source in the same positions
when the author reverses the fields.

```rbel example=duplicate-frame
(create--frame '(duplicate-coworker (from assistant) (name builder)))
=> (array "duplicate-coworker" "builder" "assistant")

(create--frame '(duplicate-coworker (name builder) (from assistant)))
=> (array "duplicate-coworker" "builder" "assistant")
```

## Preserve line endings

A bare carriage return inside a comment leaves the rest of the line
commented out. Converting it to a newline could turn an example into a
write. The client passes the file to the reader as one JSON string to
preserve those characters and any line breaks inside instructions.

```rbel code
(let source (std/json/decode-tagged (rbel/read-line rbel/stdin))
  (rbel/write-text
    (std/json/encode-tagged
      (prepend (map (graph-terminal/read-requests source) create--frame) 'array))
    rbel/stdout))
```

The [two-graph test](../../coworkers/cwr/README.md#run-a-file-of-rbel-requests)
compares replies in order, restarts both graphs, and checks that Builder
kept its new instructions while Assistant kept its original settings.
