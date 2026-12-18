# Echo value packing

```rbel code=setup
(namespace nil)
(require "pack-setup.rbel.md")
(set bench/ref '(graph message 42))
```

```rbel id=echo-pack-ref example calls=5
(bench/pack bench/ref)
=> (array "list" (array "symbol" "graph") (array "symbol" "message") (array "integer" "42"))
```
