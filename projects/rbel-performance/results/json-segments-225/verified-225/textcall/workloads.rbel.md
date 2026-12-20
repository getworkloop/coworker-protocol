# Public character, string, lookup and call controls

Use the expected strings to check the character operations before
comparing their timings. The opening helper moves items to the front
of a supplied tail, reversing their order as it goes.

```rbel code
(def benchmark-reverse-onto (items tail)
  (if items
      (benchmark-reverse-onto (cdr items) (join (car items) tail))
      tail))

(def benchmark-concatenate (prefix suffix)
  (benchmark-reverse-onto (benchmark-reverse-onto prefix nil) suffix))
```

```rbel id=repeat-bel-dedup-characters example calls=1000
(dedup "abracadabra")
=> "abrcd"
```

```rbel id=repeat-bel-string-concatenation-25 example calls=128
(benchmark-concatenate "abcdefghijklmnopqrstuvwxy" " tail")
=> "abcdefghijklmnopqrstuvwxy tail"
```

```rbel id=repeat-public-get-last-default example calls=8000
(get 'last '((first . first-value) (key1 . key1-value) (key2 . key2-value) (key3 . key3-value)
        (key4 . key4-value) (key5 . key5-value) (key6 . key6-value) (key7 . key7-value)
        (key8 . key8-value) (key9 . key9-value) (key10 . key10-value) (key11 . key11-value)
        (key12 . key12-value) (key13 . key13-value) (key14 . key14-value) (last . last-value)))
=> (last . last-value)
```

```rbel id=repeat-bel-continuation-dynamic-abort example calls=8000
(ccc (fn (c)
       (dyn abort c
         (do (abort 'a)
             (car 'b)))))
=> a
```

```rbel id=repeat-vm-uncaptured-rest-two example timing=closure calls=8000
((rbel-closure (result . rest) result) 'answer 'second)
=> answer
```

```rbel id=repeat-vm-captured-fixed-one example timing=closure calls=8000
(((rbel-closure (result) (rbel-closure (first) result)) 'answer)
 'answer)
=> answer
```
