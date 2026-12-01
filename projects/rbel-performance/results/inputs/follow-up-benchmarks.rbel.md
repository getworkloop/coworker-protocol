```rbel code
(def benchmark-second (first second) second)
```

```rbel id=bel-two-parameter-call example calls=10
(benchmark-second 'left 'right)
=> right
```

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

```rbel id=runtime-append-eight example timing=closure calls=1000
((rbel-closure (items tail) (append items tail))
 (quote (a b c d e f g h)) (quote last))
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
