
Call a named closure with two ordinary parameters in the loaded evaluator.
The body returns its second argument so the timed work is in evaluation,
application, and binding.

```rbel code
(def benchmark-second (first second) second)
```

```rbel id=bel-two-parameter-call example calls=100
(benchmark-second 'left 'right)
=> right
```

