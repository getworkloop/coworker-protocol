# Exact arithmetic

Numbers retain their exact value when arithmetic combines ordinary Bel numbers,
compact integers, and finite decimals. Results can be used in further arithmetic
and compared with values built in another representation.

The current implementation limits expanded decimal powers and materialized unary
components to 100,000. An operation that exceeds either limit signals an error.

```rbel example=exact-arithmetic-mixed-addition
(= (+ (rbel/decimal/from-text "0.5") (rbel/integer/from-text "1000"))
   (rbel/decimal/from-text "1000.5"))
=> t
```

Division may produce a fraction that has no finite decimal spelling. That
fraction remains exact when used in another operation.

```rbel example=exact-arithmetic-fraction
(= (* (/ (rbel/decimal/from-text "1") 3) 3) 1)
=> t
```

```rbel example=exact-arithmetic-rounding
(list (floor (rbel/decimal/from-text "-2.5"))
      (ceil (rbel/decimal/from-text "-2.5"))
      (round (rbel/decimal/from-text "2.5")))
=> (-3 -2 2)
```

The printer uses Bel's fractional notation for exact results.

```rbel example=exact-arithmetic-print
(to-text (/ (rbel/decimal/from-text "1") 3))
=> "1/3"
```

Numeric components are live Bel lists. Accessing a compact number's components
materializes them; changing a component changes the number.

```rbel example=exact-arithmetic-live-components
(let value (rbel/decimal/from-text "0.50")
  (let real (bel/numr value)
    (bel/xar real '-)
    (list (= value (rbel/decimal/from-text "-0.5"))
          (rbel/decimal/to-text value))))
=> (t "-0.5")
```

Zero division remains an error.

```rbel example=exact-arithmetic-division-by-zero
(bel/onerr 'division-error (/ (rbel/integer/from-text "1000") 0))
=> division-error
```
