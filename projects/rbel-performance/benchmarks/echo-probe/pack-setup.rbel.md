# Echo log encoding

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
