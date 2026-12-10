# Numeric printer checks

```rbel code
(set print-small (read '("42"))
     print-negative (read '("-7"))
     print-ratio (read '("3/2"))
     print-999 (rbel/integer/from-text "999"))
```

```rbel id=small-print example
(prs print-small)
=> "42"
```

```rbel id=negative-print example
(prs print-negative)
=> "-7"
```

```rbel id=ratio-print example
(prs print-ratio)
=> "3/2"
```

```rbel id=large-unary-print example
(prs print-999)
=> "999"
```

```rbel id=nested-numbers example
(prs (list print-small print-negative print-ratio))
=> "(42 -7 3/2)"
```
