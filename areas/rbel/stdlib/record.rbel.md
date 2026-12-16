# Records

## Create a record

A record is a list of key-value pairs. Each key appears once.
`record/create` takes alternating keys and values in field order.

```rbel code
(namespace record)
(def create fields
  (if (not fields) nil
      (not (rest fields)) (err 'missing-record-value)
      (let remaining (apply record/create (drop fields 2))
        (if (bel/get (first fields) remaining) (err 'duplicate-record-key)
            (prepend remaining (list (first fields) (second fields)))))))
(export create)
```

```rbel example=record-create
(record/create 'start 'tuesday-10 'minutes 30)
=> ((start tuesday-10) (minutes 30))

(record/create)
=> nil

(record/create 'guests '(dan alice) 'room nil)
=> ((guests (dan alice)) (room nil))

(safe (record/create 'start))
=> nil

(safe (record/create 'room 'office 'room nil))
=> nil
```

## Read a field

`record/get` retrieves the first matching value from a record represented as a list of `(key value)` entries. An absent key returns the optional default, which is `nil` when omitted. An entry whose value is `nil` retains that value. Bel’s `get` supplies the entry lookup.

```rbel code
(def get (record key (o default))
  (let entry (bel/get key record)
    (if entry (second entry) default)))
(export get)
```

```rbel example=field
(record/get '((state completed)) 'state)
=> completed

(record/get '((state completed)) 'missing)
=> nil

(record/get nil 'state 'pending)
=> pending

(record/get '((state nil)) 'state 'pending)
=> nil

(record/get '((state completed) (state pending)) 'state)
=> completed

(record/get (record/get '((result ((message_ref "message-123")))) 'result) 'message_ref)
=> "message-123"
```

## Update a record

`record/with` takes a record followed by the same key-value pairs as
`record/create`. A meeting can change length and move to a new room
in one call. The original meeting keeps its duration and location.
Each key in the update must appear once and have a value.

Each update replaces the first matching field or adds a new field at
the end. Unchanged entries can be shared between the two records.

```rbel code
(def with-entry (entry record)
  (if (not record) (list entry)
      (= (first (first record)) (first entry)) (prepend (rest record) entry)
      (prepend (record/with-entry entry (rest record)) (first record))))

(def with (record . fields)
  (foldl record/with-entry record (apply record/create fields)))
(export with-entry)
(export with)
```

```rbel example=record-with
(let meeting (record/create 'minutes 30 'room 'office)
  (let revised (record/with meeting 'minutes 60 'room 'lobby 'guests '(dan alice))
    (list revised meeting)))
=> (((minutes 60) (room lobby) (guests (dan alice))) ((minutes 30) (room office)))

(safe (record/with nil 'minutes 30 'room))
=> nil

(safe (record/with nil 'minutes 30 'minutes 60))
=> nil

(let meeting '((start tuesday-10) (minutes 30))
  (let longer (record/with meeting 'minutes 60)
    (list longer (record/get meeting 'minutes))))
=> (((start tuesday-10) (minutes 60)) 30)

(record/with '((start tuesday-10)) 'minutes 30)
=> ((start tuesday-10) (minutes 30))

(record/with nil 'minutes 30)
=> ((minutes 30))

(record/get (record/with '((start tuesday-10)) 'start nil) 'start 'missing)
=> nil

(record/with '((minutes 30) (minutes 45)) 'minutes 60)
=> ((minutes 60) (minutes 45))
```

`record/without` drops the named fields and preserves the order of the
remaining fields. Missing keys have no effect.

```rbel code
(def without (record . keys)
  (filter record (fn (entry) (not (contains? keys (first entry))))))
(export without)
```

```rbel example=record-without
(let meeting (record/create 'start 'tuesday-10 'minutes 30 'room 'office)
  (list (record/without meeting 'room 'minutes 'guests) (map meeting first)))
=> (((start tuesday-10)) (start minutes room))

(let meeting (record/create 'minutes 30 'room 'office)
  (list (record/without meeting 'room) (record/get meeting 'room)))
=> (((minutes 30)) office)

(record/without '((minutes 30)) 'room)
=> ((minutes 30))
```

## Merge records

`record/merge` combines records from left to right. The first occurrence
of a key determines its position. The last supplies its value, even when
that value is `nil`. A nested record replaces the entire previous value.

```rbel code
(def merge records
  (foldl (fn (record result)
           (if (record? record) (foldl record/with-entry result record)
               (err 'invalid-record)))
         nil records))
(export merge)
```

```rbel example=record-merge
(let defaults (record/create 'minutes 30 'room 'office)
  (let preferences (record/create 'minutes 45 'guests '(dan alice))
    (let overrides (record/create 'room nil 'minutes 60)
      (list (record/merge defaults preferences overrides)
            (record/get defaults 'minutes) (record/get preferences 'minutes)))))
=> (((minutes 60) (room nil) (guests (dan alice))) 30 45)

(record/merge '((options ((room office) (minutes 30)))) '((options ((minutes 45)))))
=> ((options ((minutes 45))))

(record/merge)
=> nil

(record/merge nil '((minutes 30)) nil)
=> ((minutes 30))

(safe (record/merge '((room office)) '((minutes))))
=> nil
```
