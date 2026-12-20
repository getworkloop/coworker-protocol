# Captured mutation and conditional dispatch

Follow the captured accumulator as the function adds one item and
then two. Each push puts the newest item first. The final reversal
restores the input order, so pushing `a` and then `b` returns `(a b)`.

```rbel id=repeat-push-1 example timing=eval calls=24
(let acc nil
  (do (map (fn (x) (push x acc)) '(a))
      (rev acc)))
=> (a)
```

```rbel id=repeat-push-2 example timing=eval calls=24
(let acc nil
  (do (map (fn (x) (push x acc)) '(a b))
      (rev acc)))
=> (a b)
```

```rbel id=repeat-push-4 example timing=eval calls=24
(let acc nil
  (do (map (fn (x) (push x acc)) '(a b c d))
      (rev acc)))
=> (a b c d)
```

```rbel id=repeat-push-8 example timing=eval calls=24
(let acc nil
  (do (map (fn (x) (push x acc)) '(a b c d e f g h))
      (rev acc)))
=> (a b c d e f g h)
```

```rbel id=repeat-set-8 example timing=eval calls=24
(let acc nil
  (do (map (fn (x) (set acc (cons x acc))) '(a b c d e f g h))
      (rev acc)))
=> (a b c d e f g h)
```

```rbel id=repeat-number-dispatch example timing=eval calls=48
(pcase (lit num (+ (t) (t)) (+ nil (t)))
  symbol 'symbol
  char 'character
  stream 'stream
  number 'number
  'unknown)
=> number
```
