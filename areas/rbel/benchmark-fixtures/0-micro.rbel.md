# RBel microsecond benchmarks

The [benchmark](../benchmark-0-micro.rbel.md) loads these inputs before timing begins.

```rbel code
(namespace bench)
(set delta-left (rbel/integer/from-text "32")
     delta-right (rbel/integer/from-text "33"))
(export delta-left)
(export delta-right)
(set exact-quarter (rbel/decimal/from-text "0.25")
     exact-half (rbel/decimal/from-text "0.5")
     exact-thousand (rbel/integer/from-text "1000")
     exact-negative (rbel/decimal/from-text "-999.5")
     exact-three (rbel/integer/from-text "3")
     exact-complex (bel/litnum bel/srone bel/srone)
     exact-small (rbel/decimal/from-text "1e-8")
     exact-tiny (rbel/decimal/from-text "1e-100")
     exact-huge (rbel/integer/from-text "18446744073709551616000000000000000000")
     exact-negative-huge (rbel/integer/from-text "-18446744073709551616000000000000000000"))
(export exact-quarter)
(export exact-half)
(export exact-thousand)
(export exact-negative)
(export exact-three)
(export exact-complex)
(export exact-small)
(export exact-tiny)
(export exact-huge)
(export exact-negative-huge)
```

```rbel code
(set exact-pop-control (map (bel/nof 21 nil) (fn (_) '+))
     exact-fresh-integers (map (bel/nof 21 nil) (fn (_) (rbel/integer/from-text "1000")))
     exact-fresh-decimals (map (bel/nof 21 nil) (fn (_) (rbel/decimal/from-text "0.001"))))
(export exact-pop-control)
(export exact-fresh-integers)
(export exact-fresh-decimals)
```

```rbel code
(def list-last (items)
  (if (bel/cdr items)
      (list-last (bel/cdr items))
      (bel/car items)))
(export list-last)
```

```rbel code
(def reverse-onto (items tail)
  (if items
      (reverse-onto (bel/cdr items) (bel/join (bel/car items) tail))
      tail))

(def concatenate (prefix suffix)
  (reverse-onto (reverse-onto prefix nil) suffix))
(export concatenate)
```

```rbel code
(set integer-left (bel/read '("3")))
(set integer-right (bel/read '("2")))
(set ratio-left (bel/read '("3/4")))
(set ratio-right (bel/read '("2/3")))
(export integer-left)
(export integer-right)
(export ratio-left)
(export ratio-right)
```

```rbel code
(set record-version (lit num (+ (t t t t t) (t)) (+ nil (t)))
     checkpoint (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
     latest-checkpoint checkpoint
     checkpoint-zero (lit num (+ nil (t)) (+ nil (t))))
(export record-version)
(export checkpoint)
(export latest-checkpoint)
(export checkpoint-zero)
```

```rbel code
(set add-eight (bel/read '("8"))
     add-five (bel/read '("5"))
     add-decimal (bel/read '(".05"))
     divide-nineteen (bel/read '("19"))
     divide-twenty (bel/read '("20")))
(export add-eight)
(export add-five)
(export add-decimal)
(export divide-nineteen)
(export divide-twenty)
```

```rbel code
(set sort-integers (bel/read '("(5 1 3 2 4)")))
(export sort-integers)
```

```rbel code
(set random-ten (bel/read '("10")))
(export random-ten)
```

```rbel code
(set dungeon-roller-input '((dungeon-crawler response 6) roller 20 7))
(export dungeon-roller-input)
```

```rbel code
(set put-rows '((a . z) (b . z) (c . z) (d . z) (e . z) (f . z) (g . z) (h . z)))
(export put-rows)
```

```rbel code
(set put-comparator (let f = (fn (x y) (f (bel/car x) y))))
(export put-comparator)
```

```rbel code
(set rem-predicate (let f put-comparator (let x 'd [no (f _ x)])))
(set keep-row '((a . z)))
(export rem-predicate)
(export keep-row)
```

```rbel code
(set refs '(message-a message-b message-c message-d message-e message-f message-g message-h))
(export refs)
```

```rbel code
(set inc-seven (lit num (+ (t t t t t t t) (t)) (+ nil (t)))
     inc-thirty-one (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
(export inc-seven)
(export inc-thirty-one)
```

```rbel code
(def pure-withs (value)
  (bel/withs (first value observed first second observed)
    (list first observed second)))
(export pure-withs)
```

```rbel code
(set fields '((status ready) (owner gm))
     destination (list 'unset))

(def read-field (record key)
  (let entry (get key record)
    (if entry (second entry) (err 'missing))))

(def store-field (destination record key)
  (bel/xar destination (read-field record key)))

(def store-twice (destination record)
  (let first (store-field destination record 'owner)
    (let observed (bel/car destination)
      (let second (store-field destination record 'status)
        (list observed (bel/car destination))))))
(export fields)
(export destination)
(export store-twice)
```

```rbel code
(def store-value (destination value)
  (bel/xar destination value))
(export store-value)
```

```rbel code
(def writes-withs (destination)
  (bel/withs (first (store-value destination 'gm)
          observed (bel/car destination)
          second (store-value destination 'ready))
    (list observed (bel/car destination))))
(export writes-withs)
```

```rbel code
(def non-tail-copy (items)
  (if (bel/no items) nil
      (bel/cons (bel/car items) (non-tail-copy (bel/cdr items)))))
(set non-tail-items '(a b c d e f g h))
(export non-tail-copy)
(export non-tail-items)
```
