```rbel code
(def benchmark-second (first second) second)
```

```rbel id=bel-two-parameter-call example calls=1200
(benchmark-second 'left 'right)
=> right
```
