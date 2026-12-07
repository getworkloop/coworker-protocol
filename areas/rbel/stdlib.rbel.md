# Standard library

`std/field` retrieves the first matching value from a record represented as a list of `(key value)` entries. An absent key returns the optional default, which is `nil` when omitted. An entry whose value is `nil` retains that value. Bel’s `get` supplies the entry lookup.

```rbel code
(def std/field (record key (o default))
  (let entry (get key record)
    (if entry (cadr entry) default)))
```

```rbel example=field
(std/field '((state completed)) 'state)
=> completed

(std/field '((state completed)) 'missing)
=> nil

(std/field nil 'state 'pending)
=> pending

(std/field '((state nil)) 'state 'pending)
=> nil

(std/field '((state completed) (state pending)) 'state)
=> completed

(std/field (std/field '((result ((message_ref "message-123")))) 'result) 'message_ref)
=> "message-123"
```

The child-process library supplies the `subprocess/` functions at startup.
Loading the library defines functions without opening any OS resources.

```rbel code
(load "subprocess.rbel.md")
```

## JSON values

JSON objects decode to `(object (key value) ...)` with string keys in sorted order. Arrays are
`(array value ...)`. Strings are Bel character lists, including `nil` for
the empty string. The symbols `t`, `false`, and `null` represent the JSON
literals. Integers within the bridge's unary representation limit decode
to Bel integers. Larger integers and decimal or exponent numbers retain
their spelling as `(number text)`.

```rbel code
(def json/decode (text)
  (rbel/json (list 'decode text)))

(def json/encode (value)
  (rbel/json (list 'encode value)))
```
