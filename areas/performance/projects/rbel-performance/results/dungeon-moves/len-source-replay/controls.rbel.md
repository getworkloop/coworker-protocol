# Original-source private len bridge screen

```rbel code
(set len-trial/eight '(a b c d e f g h)
     len-trial/long '(item-0 item-1 item-2 item-3 item-4 item-5 item-6 item-7 item-8 item-9 item-10 item-11 item-12 item-13 item-14 item-15 item-16 item-17 item-18 item-19 item-20 item-21 item-22 item-23 item-24 item-25 item-26 item-27 item-28 item-29 item-30 item-31))
```

```rbel id=len-trial-empty example calls=100
(len nil)
=> (lit num (+ nil (t)) (+ nil (t)))
```

```rbel id=len-trial-long example calls=10
(len len-trial/long)
=> (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=len-trial-long-dynamic example calls=10
(dyn lock t (dyn err (fn (message) 'caught) (len len-trial/long)))
=> (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

