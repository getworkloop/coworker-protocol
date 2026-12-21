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

; Read the tag once. For a list, the remaining fields are its elements.
(define-function unpack (x)
  (if (identical? x 'null) nil
      (string? x) x
      (not (identical? (first x) 'array)) (error 'invalid-log-record)
      (let tag (second x)
        (if (= tag "list") (map (rest (rest x)) unpack)
            (= tag "symbol") (text-to-symbol (third x))
            (= tag "integer") (rbel/integer/from-text (third x))
            (= tag "char") (first (third x))
            (error 'invalid-log-record)))))
```

## Append

Supply the position you believe is current. A successful append returns the
new position. If another writer has advanced the log, the result is the
symbol `stale`. Read the changes before deciding whether to try again.

```rbel code=append
(define-function append (cap expected value)
  (let result (rbel/capability cap
                (list 'array "append" (rbel/integer/to-text expected)
                  (std/json/encode-tagged (pack value))))
    (if (= result "stale") 'stale (rbel/integer/from-text result))))
(export append)
```

## Read or wait

Both operations return the next `(position value)` pair. At the end,
`read` returns nil and `follow` waits for one more record. To keep following,
pass the returned position to the next call.

```rbel code=observe
(define-function next (cap op after)
  (let row (rbel/capability cap (list 'array op (rbel/integer/to-text after)))
    (unless (identical? row 'null)
      (list (rbel/integer/from-text (second row))
            (unpack (std/json/decode-tagged (third row)))))))
(define-function read (cap after) (next cap "read" after))
(define-function follow (cap after) (next cap "follow" after))
(export read)
(export follow)
```
