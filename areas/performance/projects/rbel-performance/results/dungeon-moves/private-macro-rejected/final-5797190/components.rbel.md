

Time both writes and the intervening read as one operation. Each call writes the owner before reading it, then replaces it with the status.

```rbel code
(set bench/fields '((status ready) (owner gm))
     bench/destination (list 'unset))

(def bench/read-field (record key)
  (let entry (get key record)
    (if entry (cadr entry) (err 'missing))))

(def bench/store-field (destination record key)
  (xar destination (bench/read-field record key)))

(def bench/store-twice (destination record)
  (let first (bench/store-field destination record 'owner)
    (let observed (car destination)
      (let second (bench/store-field destination record 'status)
        (list observed (car destination))))))
```

```rbel id=loaded-sequential-writes example calls=10
(bench/store-twice bench/destination bench/fields)
=> (gm ready)
```

## Loaded mutation and sequencing

Prepare the destination and writer before timing. The single-call case isolates an ordinary loaded function boundary around one mutation. The sequence adds a second writer call and an intervening read with the same dynamic lock and error handler, using literal values to isolate sequencing from field lookup.

```rbel code
(def bench/store-value (destination value)
  (xar destination value))
```

```rbel id=loaded-writer-dynamic example calls=100
(dyn lock t (dyn err (fn (message) 'caught)
  (bench/store-value bench/destination 'gm)))
=> gm
```

```rbel id=loaded-two-writes-dynamic example calls=100
(dyn lock t (dyn err (fn (message) 'caught)
  (let first (bench/store-value bench/destination 'gm)
    (let observed (car bench/destination)
      (let second (bench/store-value bench/destination 'ready)
        (list observed (car bench/destination)))))))
=> (gm ready)
```

The following loaded function uses three sequential `withs` bindings for the
same two writes and intervening read. Each call replaces the destination before
reading it and checks both observed values. It independently targets 1 ms.

```rbel code
(def bench/writes-withs (destination)
  (withs (first (bench/store-value destination 'gm)
          observed (car destination)
          second (bench/store-value destination 'ready))
    (list observed (car destination))))
```

```rbel id=loaded-two-writes-withs-dynamic example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (bench/writes-withs bench/destination)))
=> (gm ready)
```

