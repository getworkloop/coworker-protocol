# Read a field from shared records

The response and the log retain the same rows. Check that the first
entry and its value retain their identity when later values alias it.

```rbel code
(namespace nil)
(set shared-value '(a b c) payload nil retained nil)
(repeat 96
  (let row (list 'other shared-value)
    (push row payload)
    (push row retained)))
(set shared-entry (list 'state shared-value))
(push shared-entry payload)
```

```rbel id=shared-entry example calls=40
(id (get 'state payload) shared-entry)
=> t
```

```rbel id=shared-value example calls=40
(id (record/get payload 'state) shared-value)
=> t
```
