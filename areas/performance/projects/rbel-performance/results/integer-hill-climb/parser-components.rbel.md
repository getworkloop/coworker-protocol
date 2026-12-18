# Decimal parser components

Each operation uses prepared input; the 999 round trip remains the acceptance
benchmark. These diagnostics include the public evaluator call.

```rbel code
(set parser-digits (rev "999")
     parser-real (parsesr "999" i10)
     parser-99 (parseint (rev "99") i10)
     parser-constant (con 'x)
     parser-fixed (fn (_) 'x)
     parser-large "-18446744073709551616000000000000000000"
     parser-descriptor (list 'lit 'num 'foreign 'integer
                             (list 'foreign-integer "-18446744073709551616000000000000000000")))
```

```rbel id=parsenum-999 example
(do (parsenum "999" i10) 'done)
=> done
```

```rbel id=validi-999 example
(validi "999" i10)
=> nil
```

```rbel id=validr-999 example
(validr "999" i10)
=> t
```

```rbel id=validd-999 example
(validd "999" i10)
=> t
```

```rbel id=parsed-999 example
(do (parsed "999" i10) 'done)
=> done
```

```rbel id=parseint-999 example
(do (parseint parser-digits i10) 'done)
=> done
```

```rbel id=buildnum-999 example
(do (buildnum parser-real srzero) 'done)
=> done
```

```rbel id=parsesr-999 example
(do (parsesr "999" i10) 'done)
=> done
```

```rbel id=unary-product-ten-by-99 example
(do (i* i10 parser-99) 'done)
=> done
```

```rbel id=integer-digit-9 example
(rbel/integer/digit \9)
=> t
```

```rbel id=all-decimal-digits example
(all rbel/integer/digit "18446744073709551616000000000000000000")
=> t
```

```rbel id=map-rest-constant example
(map parser-constant '(a b c d e f g h))
=> (x x x x x x x x)
```

```rbel id=map-fixed-constant example
(map parser-fixed '(a b c d e f g h))
=> (x x x x x x x x)
```

```rbel id=large-finite-spine example
(rbel/integer/finite-spine parser-large parser-large)
=> t
```

```rbel id=private-finite-spine example timing=closure
((rbel-closure (source) (rbel/finite-spine source source))
 "-18446744073709551616000000000000000000")
=> t
```

```rbel id=large-string-predicate example
(string parser-large)
=> t
```

```rbel id=large-native-compact example
(rbel/integer/compact? parser-descriptor)
=> t
```

```rbel id=large-copy example
(append parser-large nil)
=> "-18446744073709551616000000000000000000"
```
