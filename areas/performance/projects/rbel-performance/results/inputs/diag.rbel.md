```rbel code
(def benchmark-last (items)
  (if (cdr items)
      (benchmark-last (cdr items))
      (car items)))
```

```rbel id=bel-list-traversal-32 example calls=3
(benchmark-last '(a a a a a a a a a a a a a a a a
                    a a a a a a a a a a a a a a a target))
=> target
```

```rbel code
(def benchmark-reverse-onto (items tail)
  (if items
      (benchmark-reverse-onto (cdr items) (join (car items) tail))
      tail))

(def benchmark-concatenate (prefix suffix)
  (benchmark-reverse-onto (benchmark-reverse-onto prefix nil) suffix))
```

```rbel id=bel-string-concatenation-25 example
(benchmark-concatenate "abcdefghijklmnopqrstuvwxy" " tail")
=> "abcdefghijklmnopqrstuvwxy tail"
```

```rbel id=repl-checked-submission example timing=repl-submit lines=256
"'ready => ready"
=> t
```
