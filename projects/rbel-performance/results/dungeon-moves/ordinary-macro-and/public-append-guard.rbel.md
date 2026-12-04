```rbel code
(def benchmark-last (items)
  (if (cdr items)
      (benchmark-last (cdr items))
      (car items)))
```

```rbel id=bel-append-eight example
(append '(a b c d e f g h) 'last)
=> (a b c d e f g h . last)
```

```rbel id=bel-append-eight-long example calls=10000
(append '(a b c d e f g h) 'last)
=> (a b c d e f g h . last)
```

```rbel code
(def benchmark-reverse-onto (items tail)
  (if items
      (benchmark-reverse-onto (cdr items) (join (car items) tail))
      tail))

(def benchmark-concatenate (prefix suffix)
  (benchmark-reverse-onto (benchmark-reverse-onto prefix nil) suffix))
```

```rbel code
(set bench-integer-left (read '("3")))
(set bench-integer-right (read '("2")))
(set bench-ratio-left (read '("3/4")))
(set bench-ratio-right (read '("2/3")))
```

```rbel code
(set bench/record-version (lit num (+ (t t t t t) (t)) (+ nil (t)))
     bench/checkpoint (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
     bench/latest-checkpoint bench/checkpoint
     bench/checkpoint-zero (lit num (+ nil (t)) (+ nil (t))))
```

```rbel code
(set bench-add-eight (read '("8"))
     bench-add-five (read '("5"))
     bench-add-decimal (read '(".05"))
     bench-divide-nineteen (read '("19"))
     bench-divide-twenty (read '("20")))
```

```rbel code
(set bench-sort-integers (read '("(5 1 3 2 4)")))
```

```rbel code
(set bench-random-ten (read '("10")))
```

```rbel code
(set bench-dungeon-roller-input '((dungeon-crawler response 6) roller 20 7))
```

```rbel code
(set bench-put-rows '((a . z) (b . z) (c . z) (d . z) (e . z) (f . z) (g . z) (h . z)))
```

```rbel code
(set bench-put-comparator (let f = (fn (x y) (f (car x) y))))
```

```rbel code
(set bench-rem-predicate (let f bench-put-comparator (let x 'd [no (f _ x)])))
(set bench-keep-row '((a . z)))
```

```rbel code
(set bench/refs '(message-a message-b message-c message-d message-e message-f message-g message-h))
```

```rbel code
(set bench/inc-seven (lit num (+ (t t t t t t t) (t)) (+ nil (t)))
     bench/inc-thirty-one (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
```

```rbel code
(def bench/pure-withs (value)
  (withs (first value observed first second observed)
    (list first observed second)))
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

```rbel code
(def bench/writes-withs (destination)
  (withs (first (bench/store-value destination 'gm)
          observed (car destination)
          second (bench/store-value destination 'ready))
    (list observed (car destination))))
```
