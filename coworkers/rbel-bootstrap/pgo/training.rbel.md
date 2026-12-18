# Generic RBel runtime profile inputs

```rbel id=train-public-append example calls=1000
(append '(red blue green) '(left right))
=> (red blue green left right)
```

```rbel id=train-public-map example calls=1000
(map '((left a) (right b) (up c) (down d)) first)
=> (left right up down)
```

```rbel id=train-sequential-bindings example calls=300
(dyn lock t (dyn err (fn (message) 'caught)
  (with (first 'ready second first third second)
    (list first second third))))
=> (ready ready ready)
```

```rbel id=train-checked-submission example timing=repl-submit lines=64
"(identical? 'present 'present) => t"
=> t
```
