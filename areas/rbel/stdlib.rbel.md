# Standard library

`field` retrieves the first matching value from a record represented as a list of `(key value)` entries. An absent key returns the optional default, which is `nil` when omitted. An entry whose value is `nil` retains that value. Bel’s `get` supplies the entry lookup.

The planned library naming convention will rename this helper to `std/field` together with its callers. The current implementation still uses `field`.

```rbel code
(def field (record key (o default))
  (let entry (get key record)
    (if entry (cadr entry) default)))
```

```rbel example=field
(field '((state completed)) 'state)
=> completed

(field '((state completed)) 'missing)
=> nil

(field nil 'state 'pending)
=> pending

(field '((state nil)) 'state 'pending)
=> nil

(field '((state completed) (state pending)) 'state)
=> completed

(field (field '((result ((message_ref "message-123")))) 'result) 'message_ref)
=> "message-123"
```
