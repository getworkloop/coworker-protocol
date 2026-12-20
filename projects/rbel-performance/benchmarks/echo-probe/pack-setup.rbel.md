# Echo log encoding

The [packing benchmark](benchmark-echo-pack.rbel.md) needs a way to
distinguish a symbol from a string with the same spelling. The encoder
tags symbols and leaves strings intact. For a list, it tags the list
and applies the same rules to each element.

```rbel code
(namespace nil)
(def bench/pack (x)
  (if (not x) 'null
      (symbol? x) (list 'array "symbol" (symbol-to-text x))
      (id (type x) 'char) (list 'array "char" (list x))
      (string? x) x
      (integer? x) (list 'array "integer" (rbel/integer/to-text x))
      (list? x) (cons 'array (cons "list" (map x bench/pack)))
      (err 'unsupported-log-value)))
```
