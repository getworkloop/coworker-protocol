# A durable log

Two RBel programs can share a sequence of records. The host binds one local
SQLite file as the capability named `"log"`. Position zero means the beginning.
Save the position of the last record you have processed to resume after it.

## Preserve data

Tag symbols, integers, characters and proper lists so they survive a JSON
round trip alongside strings. Integer digits travel as text. A record that
looks like a program stays data when read back.

```rbel code=records
(namespace log)
(define-function pack (x)
  (if (not x) 'null
      (symbol? x) (list 'array "symbol" (symbol-to-text x))
      (identical? (type x) 'char) (list 'array "char" (list x))
      (string? x) x
      (integer? x) (list 'array "integer" (rbel/integer/to-text x))
      (list? x) (prepend (prepend (map x pack) "list") 'array)
      (error 'unsupported-log-value)))
```

## Read a saved value

The JSON decoder marks an array with the symbol `array`. The first field
after that marker is the tag. For a list, each remaining field holds one
element. Call `unpack` on each element so nested lists keep their shape.

```rbel code=unpack
(def unpack (record)
  (if (identical? record 'null) nil
      (string? record) record
      (not (identical? (first record) 'array)) (error 'invalid-log-record)
      (with (fields (rest record)
             tag (first fields))
        (if (= tag "list") (map (rest fields) unpack)
            (= tag "symbol") (text-to-symbol (second fields))
            (= tag "integer") (rbel/integer/from-text (second fields))
            (= tag "char") (first (second fields))
            (error 'invalid-log-record)))))
```

The first `"list"` tells the reader how to interpret the fields. The next
`"list"` is ordinary text. Adding an array makes the second element a list.

```rbel example=unpack
(unpack '(array "list" "list" "hello"))
=> ("list" "hello")

(unpack '(array "list" "list" (array "list" "hello")))
=> ("list" ("hello"))
```

## Read and write an entry outside the live log

A room upgrade edits a staged copy of the database. Use the same codec
for each SQLite entry there as for a live append or read. The caller
supplies the entry text and handles the database position.

```rbel code=entries
(define-function encode--entry (value) (std/json/encode-tagged (pack value)))
(define-function decode--entry (text) (unpack (std/json/decode-tagged text)))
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
