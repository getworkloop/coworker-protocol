# Prepare graph requests for the desktop-v2 test client

Use the CLI's reader on the client. Only this adapter needs to know the
existing frame layout. The connection supplies identity and the caller
supplies a fresh ID for each write.

```rbel code
(namespace nil)
(require "~@/areas/cwr/adapters/graph-terminal.rbel.md")

(define-function frame ((op . fields))
  (if (identical? op 'list-coworkers) '(array "list-coworkers")
      (list 'array (symbol-to-text op) (symbol-to-text (record/get fields 'name))
        (if (identical? op 'duplicate-coworker) (symbol-to-text (record/get fields 'from))
            (bel/cons 'object
              (map (record/without fields 'name)
                (function ((key value))
                  (list (symbol-to-text key)
                        (if (identical? key 'default) (symbol-to-text value) value)))))))))
```

## Read the file and return the messages

The test client passes the whole file as one JSON string so line endings
inside comments and instructions reach the RBel reader unchanged.

```rbel code
(let source (std/json/decode-tagged (rbel/read-line rbel/stdin))
  (rbel/write-text
    (std/json/encode-tagged (bel/cons 'array (map (graph-terminal/read-requests source) frame)))
    rbel/stdout))
```
