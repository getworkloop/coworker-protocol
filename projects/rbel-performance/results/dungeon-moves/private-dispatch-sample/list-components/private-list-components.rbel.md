# Prepared private list components on 2eaf829

These use the existing closure timing path: the actual private callback, input
cells and caller closure are prepared outside the timer. Recursive helper calls
are part of each wrapper measurement. Count and tail checks are independent.

```rbel id=some-atom-two-pairs example timing=closure calls=2000
((rbel-closure (f xs) (some f xs)) atom (quote ((a) (b))))
=> nil
```

```rbel id=some-atom-second-tail example timing=closure calls=2000
((rbel-closure (f xs) (some f xs)) atom (quote ((a) b)))
=> (b)
```

```rbel id=some-no-two-present example timing=closure calls=2000
((rbel-closure (f xs) (some f xs)) no (quote ((a) (b))))
=> nil
```

```rbel id=callback-atom-pair example timing=closure calls=10000
(atom (quote (a)))
=> nil
```

```rbel id=callback-no-present example timing=closure calls=10000
(no (quote (a)))
=> nil
```

```rbel id=reduce-join-two example timing=closure calls=2000
((rbel-closure (f xs) (reduce f xs)) join (quote (a b)))
=> (a . b)
```

```rbel id=reduce-join-three example timing=closure calls=2000
((rbel-closure (f xs) (reduce f xs)) join (quote (a b c)))
=> (a b . c)
```

```rbel id=callback-join example timing=closure calls=10000
(join (quote a) (quote b))
=> (a . b)
```

```rbel id=some-count-tail-proof example timing=closure calls=1
((rbel-closure (xs)
   (let counter (join nil nil)
     (let result (some (fn (x) (let ignored (xdr counter (join x (cdr counter))) (atom x))) xs)
       (list (id result (cdr xs)) (cdr counter)))))
 (quote ((a) b)))
=> (t (b (a)))
```

```rbel id=reduce-count-proof example timing=closure calls=1
((rbel-closure (xs)
   (let counter (join nil nil)
     (let result (reduce (fn (a b) (let ignored (xdr counter (join a (cdr counter))) (join a b))) xs)
       (list result (cdr counter)))))
 (quote (a b c)))
=> ((a b . c) (a b))
```

```rbel id=map-car-two example timing=closure calls=2000
((rbel-closure (f xs) (map f xs)) car (quote ((a) (b))))
=> (a b)
```

```rbel id=callback-car example timing=closure calls=10000
(car (quote (a)))
=> a
```
