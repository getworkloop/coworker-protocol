# Echo value packing

What does it cost to encode a single message reference? The
[encoder](pack-setup.rbel.md) preserves the order and type of all
three parts. The last field carries the integer tag even though the
digits travel as text.

```rbel code=setup
(namespace nil)
(require "pack-setup.rbel.md")
(set bench/ref '(graph message 42))
```

```rbel id=echo-pack-ref example calls=5
(bench/pack bench/ref)
=> (array "list" (array "symbol" "graph") (array "symbol" "message") (array "integer" "42"))
```
