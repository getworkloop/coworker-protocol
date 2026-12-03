# Reads and writes through loaded Bel functions

The Dungeon moves call ordinary functions that read records, make nested
calls, and change existing cells. Prepare one record and one mutable
destination before timing. Reading after each write makes the order of
the writes observable.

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

```rbel id=loaded-field-read example calls=10
(bench/read-field bench/fields 'status)
=> ready
```

```rbel id=loaded-tail-write example calls=10
(bench/store-field bench/destination bench/fields 'owner)
=> gm
```

```rbel id=loaded-sequential-writes example calls=10
(bench/store-twice bench/destination bench/fields)
=> (gm ready)
```

The control below uses the same function bodies and fixture in the
bootstrap VM. The benchmark prepares the lexical functions and operands
once. Timing includes both writes, the intervening read, and construction
of the result. This gives the evaluator experiments a comparison point
for the cost of executing the underlying operations.

```rbel id=bootstrap-sequential-writes example timing=closure calls=1000
((let read-field
      (fn (record key)
        (let entry (get key record)
          (if entry (cadr entry) (err 'missing))))
   (let store-field
        (fn (destination record key)
          (xar destination (read-field record key)))
     (fn (destination record)
       (let first (store-field destination record 'owner)
         (let observed (car destination)
           (let second (store-field destination record 'status)
             (list observed (car destination))))))))
 (list 'unset) '((status ready) (owner gm)))
=> (gm ready)
```
