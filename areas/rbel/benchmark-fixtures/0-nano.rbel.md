# RBel nanosecond benchmarks

The [benchmark](../benchmark-0-nano.rbel.md) loads these inputs before timing begins.

```rbel code
(namespace bench)
(set exact-nano-integer (rbel/integer/from-text "1000")
     exact-nano-decimal (rbel/decimal/from-text "0.25"))
(export exact-nano-integer)
(export exact-nano-decimal)
```

```rbel code
(def list-second (first second) second)
(export list-second)
```
