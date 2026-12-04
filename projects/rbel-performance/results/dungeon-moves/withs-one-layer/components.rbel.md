# Exact official withs component screen

```rbel code
(def bench/pure-withs (value)
  (withs (first value observed first second observed)
    (list first observed second)))
```

```rbel id=pure-loaded-withs-dynamic example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (bench/pure-withs 'gm)))
=> (gm gm gm)
```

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
