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

```rbel id=numeric-output-fresh example
(let first (prs print-small)
  (let second (prs print-small)
    (xar first \9)
    (list (no (id first second)) second)))
=> (t "42")
```

```rbel id=compact-print-declines example
(onerr 'unsupported (prs (rbel/integer/from-text "1000")))
=> unsupported
```

## Wide fraction

```rbel code
(set printer-wide-fraction (list 'lit 'num (list '+ (list 't) '(t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t)) (list '+ nil (list 't))))
```

```rbel id=wide-fraction-print example
(prs printer-wide-fraction)
=> "1/200"
```
