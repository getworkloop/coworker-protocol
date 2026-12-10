# Split controls

```rbel code
(def split-control (f xs (o acc))
  (if (or (atom xs) (f (car xs)))
      (list acc xs)
      (split-control f (cdr xs) (snoc acc (car xs)))))
(def split-control-fixed (f xs acc)
  (if (or (atom xs) (f (car xs)))
      (list acc xs)
      (split-control-fixed f (cdr xs) (snoc acc (car xs)))))
(set split-control-dot (is \.) split-control-sign signc)
```

```rbel id=original-dot example
(split split-control-dot "999")
=> ("999" nil)
```

```rbel id=control-dot example
(split-control split-control-dot "999")
=> ("999" nil)
```

```rbel id=original-first example
(split split-control-sign "+999")
=> (nil "+999")
```

```rbel id=control-first example
(split-control split-control-sign "+999")
=> (nil "+999")
```

```rbel id=original-middle example
(split split-control-dot "99.9")
=> ("99" ".9")
```

```rbel id=control-middle example
(split-control split-control-dot "99.9")
=> ("99" ".9")
```

```rbel id=control-fixed-dot example
(split-control-fixed split-control-dot "999" nil)
=> ("999" nil)
```

```rbel id=control-fixed-first example
(split-control-fixed split-control-sign "+999" nil)
=> (nil "+999")
```

```rbel id=control-fixed-middle example
(split-control-fixed split-control-dot "99.9" nil)
=> ("99" ".9")
```
