# Exact official secondary cases with prepared input definitions

```rbel code
(set bench/refs '(message-a message-b message-c message-d message-e message-f message-g message-h))
```

```rbel code
(set bench/inc-seven (lit num (+ (t t t t t t t) (t)) (+ nil (t)))
     bench/inc-thirty-one (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
```

```rbel id=increment-seven-dynamic example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (inc bench/inc-seven)))
=> (lit num (+ (t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=increment-thirty-one-dynamic example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (inc bench/inc-thirty-one)))
=> (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=len-eight-symbols-dynamic example calls=10
(dyn lock t (dyn err (fn (message) 'caught) (len bench/refs)))
=> (lit num (+ (t t t t t t t t) (t)) (+ nil (t)))
```

