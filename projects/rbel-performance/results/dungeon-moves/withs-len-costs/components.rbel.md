# Eight-symbol len and three sequential bindings

```rbel code
(set bench/refs '(message-a message-b message-c message-d message-e message-f message-g message-h)
     bench/destination (list 'unset))
(def bench/store-value (destination value)
  (xar destination value))
(def bench/pure-withs (value)
  (withs (first value observed first second observed)
    (list first observed second)))
(def bench/pure-let (value)
  (let first value
    (let observed first
      (let second observed
        (list first observed second)))))
(def bench/writes-withs (destination)
  (withs (first (bench/store-value destination 'gm)
          observed (car destination)
          second (bench/store-value destination 'ready))
    (list observed (car destination))))
(def bench/writes-let (destination)
  (let first (bench/store-value destination 'gm)
    (let observed (car destination)
      (let second (bench/store-value destination 'ready)
        (list observed (car destination))))))
```

```rbel id=len-eight-symbols example calls=10
(len bench/refs)
=> (lit num (+ (t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=len-eight-symbols-dynamic example calls=10
(dyn lock t (dyn err (fn (message) 'caught) (len bench/refs)))
=> (lit num (+ (t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=pure-loaded-withs example calls=100
(bench/pure-withs 'gm)
=> (gm gm gm)
```

```rbel id=pure-loaded-let example calls=100
(bench/pure-let 'gm)
=> (gm gm gm)
```

```rbel id=pure-loaded-withs-dynamic example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (bench/pure-withs 'gm)))
=> (gm gm gm)
```

```rbel id=pure-loaded-let-dynamic example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (bench/pure-let 'gm)))
=> (gm gm gm)
```

```rbel id=loaded-two-writes-withs-dynamic example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (bench/writes-withs bench/destination)))
=> (gm ready)
```

```rbel id=loaded-two-writes-let-dynamic example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (bench/writes-let bench/destination)))
=> (gm ready)
```
