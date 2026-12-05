# Closure lookup with three lexical captures

Prepared call through a three-name captured scope to a global symbol. The
third lexical name is longer than the global so the scope overflow lookup
can decline by length. The controls cover a same-length collision, an
overflow hit and a two-slot scope.

```rbel id=scope-overflow-miss-prepared example timing=closure calls=100000
(((rbel-closure (first second captured-name) (rbel-closure nil t))
  (quote left) (quote right) (quote captured)))
=> t
```

```rbel id=scope-overflow-collision-prepared example timing=closure calls=100000
(((rbel-closure (first second z) (rbel-closure nil t))
  (quote left) (quote right) (quote captured)))
=> t
```

```rbel id=scope-overflow-hit-prepared example timing=closure calls=100000
(((rbel-closure (first second captured-name) (rbel-closure nil captured-name))
  (quote left) (quote right) (quote captured)))
=> captured
```

```rbel id=scope-two-inline-miss-prepared example timing=closure calls=100000
(((rbel-closure (first second) (rbel-closure nil t))
  (quote left) (quote right)))
=> t
```
