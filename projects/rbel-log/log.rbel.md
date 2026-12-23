# A durable log

Two RBel programs can share a sequence of records. The host binds one local
SQLite file as the capability named `"log"`. Position zero means the beginning.
Save the position of the last record you have processed to resume after it.

## Preserve data

The host stores one JSON value per SQLite entry. It preserves symbols,
characters, integers and lists, including timestamps written by older
hosts. RBel passes the original value and gets it back on read. The host
never evaluates a saved value.

A room upgrade uses the same codec for a staged copy of the database.
The caller supplies the entry text and handles the database position.

```rbel code=entries
(namespace log)
(define-function encode--entry (value) (rbel/capability "log/encode-entry" value))
(define-function decode--entry (text) (rbel/capability "log/decode-entry" text))
(export encode--entry)
(export decode--entry)
```

## Append

The host takes a list of text values such as `("append" "0" "null")`.
Only the last field holds the encoded record. The cursor stays decimal
text so both hosts can represent every SQLite position.

Supply the position you believe is current. A successful append returns the
new position. If another writer has advanced the log, the result is the
symbol `stale`. Read the changes before deciding whether to try again.

```rbel code=append
(define-function append (cap expected value)
  (let result (rbel/capability cap
                (list "append" (rbel/integer/to-text expected)
                  (encode--entry value)))
    (if (= result "stale") 'stale (rbel/integer/from-text result))))
(export append)
```

## Read or wait

Both operations return the next `(position value)` pair. At the end,
`read` returns nil and `follow` waits for one more record. To keep following,
pass the returned position to the next call.

```rbel code=observe
(define-function next (cap op after)
  (let row (rbel/capability cap (list op (rbel/integer/to-text after)))
    (when row
      (list (rbel/integer/from-text (first row))
            (decode--entry (second row))))))
(define-function read (cap after) (next cap "read" after))
(define-function follow (cap after) (next cap "follow" after))
(export read)
(export follow)
```
