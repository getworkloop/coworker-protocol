# Prepared private arithmetic and composition probes

```rbel id=private-inc-0 example timing=closure calls=100
(inc (lit num (+ nil (t)) (+ nil (t))))
=> (lit num (+ (t) (t)) (+ nil (t)))
```

```rbel id=private-inc-7 example timing=closure calls=100
(inc (lit num (+ (t t t t t t t) (t)) (+ nil (t))))
=> (lit num (+ (t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=private-inc-31 example timing=closure calls=100
(inc (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
=> (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=private-compose-construction example timing=closure calls=100
((fn () (no (no (compose inc len cdr)))))
=> t
```

```rbel id=private-precomposed-scalar-0 example timing=closure calls=100
((compose inc idfn idfn) (lit num (+ nil (t)) (+ nil (t))))
=> (lit num (+ (t) (t)) (+ nil (t)))
```

```rbel id=private-construct-and-invoke-scalar-0 example timing=closure calls=100
((fn (n) ((compose inc idfn idfn) n)) (lit num (+ nil (t)) (+ nil (t))))
=> (lit num (+ (t) (t)) (+ nil (t)))
```

```rbel id=private-precomposed-scalar-7 example timing=closure calls=100
((compose inc idfn idfn) (lit num (+ (t t t t t t t) (t)) (+ nil (t))))
=> (lit num (+ (t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=private-construct-and-invoke-scalar-7 example timing=closure calls=100
((fn (n) ((compose inc idfn idfn) n)) (lit num (+ (t t t t t t t) (t)) (+ nil (t))))
=> (lit num (+ (t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=private-precomposed-scalar-31 example timing=closure calls=100
((compose inc idfn idfn) (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
=> (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=private-construct-and-invoke-scalar-31 example timing=closure calls=100
((fn (n) ((compose inc idfn idfn) n)) (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
=> (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=private-precomposed-len-1 example timing=closure calls=100
((compose inc len cdr) '(item))
=> (lit num (+ (t) (t)) (+ nil (t)))
```

```rbel id=private-direct-len-step-1 example timing=closure calls=100
((fn (xs) (inc (len (cdr xs)))) '(item))
=> (lit num (+ (t) (t)) (+ nil (t)))
```

```rbel id=private-precomposed-len-8 example timing=closure calls=100
((compose inc len cdr) '(item item item item item item item item))
=> (lit num (+ (t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=private-direct-len-step-8 example timing=closure calls=100
((fn (xs) (inc (len (cdr xs)))) '(item item item item item item item item))
=> (lit num (+ (t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=private-precomposed-len-32 example timing=closure calls=100
((compose inc len cdr) '(item item item item item item item item item item item item item item item item item item item item item item item item item item item item item item item item))
=> (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=private-direct-len-step-32 example timing=closure calls=100
((fn (xs) (inc (len (cdr xs)))) '(item item item item item item item item item item item item item item item item item item item item item item item item item item item item item item item item))
=> (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

