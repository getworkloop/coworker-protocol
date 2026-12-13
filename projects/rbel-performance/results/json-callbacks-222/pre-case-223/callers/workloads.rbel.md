# Repeated public calls and binding checks

These are supplementary comparisons for short timing signals.
The benchmark checks each example and then times a loop over
the same prepared public call or private closure. Multiply
the reported average by the indicated call count to recover
the time spent in the loop. This is a stress check. Production
traffic and call counts vary. The loaded two-write function
additionally performs two lookups, the second at the first row,
with observable reads and writes inside each timed call.

```rbel id=repeat-public-get-first-id example calls=8000
(get 'first '((first . first-value) (key1 . key1-value) (key2 . key2-value) (key3 . key3-value)
        (key4 . key4-value) (key5 . key5-value) (key6 . key6-value) (key7 . key7-value)
        (key8 . key8-value) (key9 . key9-value) (key10 . key10-value) (key11 . key11-value)
        (key12 . key12-value) (key13 . key13-value) (key14 . key14-value) (last . last-value)) id)
=> (first . first-value)
```

```rbel id=repeat-bel-append-eight example calls=8000
(append '(a b c d e f g h) 'last)
=> (a b c d e f g h . last)
```

```rbel id=repeat-scope-overflow-miss-prepared example timing=closure calls=8000
(((rbel-closure (first second captured-name) (rbel-closure nil t))
  (quote left) (quote right) (quote captured)))
=> t
```

```rbel id=repeat-runtime-append-eight example timing=closure calls=8000
((rbel-closure (items tail) (append items tail))
 (quote (a b c d e f g h)) (quote last))
=> (a b c d e f g h . last)
```

```rbel id=repeat-bootstrap-reduce-join-two example timing=closure calls=8000
((rbel-closure (f xs) (reduce f xs)) join (quote (a b)))
=> (a . b)
```

```rbel code
(def benchmark-last (items)
  (if (cdr items)
      (benchmark-last (cdr items))
      (car items)))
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

```rbel id=repeat-bel-list-traversal-16 example calls=1000
(benchmark-last '(a a a a a a a a a a a a a a a target))
=> target
```

```rbel id=repeat-loaded-sequential-writes example calls=128
(bench/store-twice bench/destination bench/fields)
=> (gm ready)
```

```rbel id=repeat-bel-list-traversal-8 example calls=1000
(benchmark-last '(a a a a a a a target))
=> target
```

```rbel id=repeat-bel-list-traversal-32 example calls=1000
(benchmark-last '(a a a a a a a a a a a a a a a a
                    a a a a a a a a a a a a a a a target))
=> target
```

```rbel code
(def benchmark-second (first second) second)
```

```rbel id=repeat-bel-two-parameter-call example calls=8000
(benchmark-second 'left 'right)
=> right
```

```rbel code
(set bench-random-ten (read '("10")))
```

```rbel id=repeat-bel-nof-rand-ten example calls=128
(do (nof bench-random-ten (rand bench-random-ten))
    t)
=> t
```

```rbel code
(set bench/refs '(message-a message-b message-c message-d message-e message-f message-g message-h))
```

```rbel id=repeat-len-eight-symbols-dynamic example calls=128
(dyn lock t (dyn err (fn (message) 'caught) (len bench/refs)))
=> (lit num (+ (t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=repeat-launch-apply-or example calls=8000
(apply or '(nil t))
=> t
```

```rbel code
(set bench-integer-left (read '("3")))
(set bench-integer-right (read '("2")))
(set bench-ratio-left (read '("3/4")))
(set bench-ratio-right (read '("2/3")))
```

```rbel id=repeat-public-get-last-id example calls=8000
(get 'last '((first . first-value) (key1 . key1-value) (key2 . key2-value) (key3 . key3-value)
        (key4 . key4-value) (key5 . key5-value) (key6 . key6-value) (key7 . key7-value)
        (key8 . key8-value) (key9 . key9-value) (key10 . key10-value) (key11 . key11-value)
        (key12 . key12-value) (key13 . key13-value) (key14 . key14-value) (last . last-value)) id)
=> (last . last-value)
```

```rbel id=repeat-launch-cons-list example calls=8000
(cons 'red 'green '(blue gold silver))
=> (red green blue gold silver)
```

```rbel id=repeat-bel-compare-integers example calls=1000
(> bench-integer-left bench-integer-right)
=> t
```

```rbel id=repeat-bel-compare-ratios example calls=1000
(> bench-ratio-left bench-ratio-right)
=> t
```

```rbel id=repeat-append-prefix-512 example timing=closure calls=128
(append '(
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  ) '(tail))
=> (
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  tail)
```

```rbel id=repeat-vm-captured-rest-two example timing=closure calls=8000
(((rbel-closure (result) (rbel-closure (first . rest) result)) 'answer)
 'answer 'second)
=> answer
```

```rbel id=repeat-bel-catch-throw example calls=8000
(catch
  (throw 'a)
  (/ 1 0))
=> a
```

```rbel id=repeat-populated-scope-caller example timing=closure calls=8000
(((rbel-closure (first second captured-name)
    (rbel-closure (expected) (id t expected)))
  (quote left) (quote right) (quote captured)) (quote t))
=> t
```
