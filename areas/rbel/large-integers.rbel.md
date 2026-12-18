# Exact integers for interchange

RBel programs can carry signed integers as decimal text without building a unary
numerator. Use `rbel/integer/from-text` to create a number and
`rbel/integer/to-text` to recover its digits for interchange.

## Convert decimal text

The constructor accepts decimal digits with an optional minus sign. The text function returns canonical decimal text, and `number?` recognizes the result.

```rbel example=exact-integer-1
(let value (rbel/integer/from-text "9007199254740993")
  (list (number? value) (rbel/integer/to-text value)))
=> (t "9007199254740993")
```

```rbel example=exact-integer-2
(rbel/integer/to-text (rbel/integer/from-text "-09007199254740993"))
=> "-9007199254740993"
```

## Keep values independent of text

The constructor copies its input, and each extraction returns a fresh string. Mutating either string leaves the integer unchanged.

```rbel example=exact-integer-3
(let text "0009007199254740993"
  (let value (rbel/integer/from-text text)
    (bel/xar (bel/cdr (bel/cdr (bel/cdr text))) \8)
    (rbel/integer/to-text value)))
=> "9007199254740993"
```

```rbel example=exact-integer-4
(let value (rbel/integer/from-text "-9007199254740993")
  (let text (rbel/integer/to-text value)
    (bel/xar (bel/cdr text) \8)
    (rbel/integer/to-text value)))
=> "-9007199254740993"
```

```rbel example=exact-integer-5
(let value (rbel/integer/from-text "9007199254740993")
  (not (bel/id (rbel/integer/to-text value) (rbel/integer/to-text value))))
=> t
```

## Use ordinary and compact integers

Zero is canonicalized. Magnitudes below 1,000 use ordinary Bel integers; larger values use a compact representation. Arithmetic can combine compact and ordinary numbers, and invalid decimal text is rejected.

```rbel example=exact-integer-6
(rbel/integer/to-text (rbel/integer/from-text "-0"))
=> "0"
```

```rbel example=exact-integer-7
(rbel/integer/to-text (rbel/integer/from-text "999"))
=> "999"
```

```rbel example=exact-integer-8
(rbel/integer/to-text (rbel/integer/from-text "1000"))
=> "1000"
```

```rbel example=exact-integer-9
(= (+ (rbel/integer/from-text "1000") 1) (rbel/integer/from-text "1001"))
=> t
```

```rbel example=exact-integer-10
(= (+ (rbel/integer/from-text "9007199254740993") 1) (rbel/integer/from-text "9007199254740994"))
=> t
```

```rbel example=exact-integer-11
(bel/onerr 'invalid (rbel/integer/from-text "12.5"))
=> invalid
```

```rbel example=exact-integer-12
(let value (rbel/integer/from-text "-18446744073709551616000000000")
  (rbel/integer/to-text value))
=> "-18446744073709551616000000000"
```

## Compare and use integers in collections

Equality compares compact integers by value, including against ordinary integers. An earlier mismatch can settle a comparison before reaching a later value. Collection lookups use the same equality.

```rbel example=exact-integer-13
(let value (list 'lit 'num 'foreign 'integer (list 'foreign-integer "42"))
  (= (list value) (list 42)))
=> t
```

```rbel example=exact-integer-14
(let value (rbel/integer/from-text "9007199254740993")
  (= (list 'a value) (list 'b value)))
=> nil
```

```rbel example=exact-integer-15
(let value (rbel/integer/from-text "9007199254740993")
  (= 'first 'different value))
=> nil
```

```rbel example=exact-integer-16
(let value (rbel/integer/from-text "9007199254740993")
  (= 'first 'first value))
=> nil
```

```rbel example=exact-integer-17
(let value (list 'lit 'num 'foreign 'integer (list 'foreign-integer "42"))
  (not (not (bel/mem (list value) (list (list 42))))))
=> t
```

```rbel example=exact-integer-18
(let value (list 'lit 'num 'foreign 'integer (list 'foreign-integer "42"))
  (bel/cadr (get (list value) (list (list (list 42) 'found)))))
=> found
```

```rbel example=exact-integer-19
(let value (rbel/integer/from-text "9007199254740993")
  (get 'wanted (list (list (list value) 'skipped) '(wanted found))))
=> (wanted found)
```

## Recognize valid representations

Recognition and equality share a representation check captured at installation. Public `number` and arithmetic bindings remain rebindable. Invalid or cyclic descriptors are not numbers.

```rbel example=exact-integer-20
(let value (rbel/integer/from-text "9007199254740993")
  (let text (bel/cadr (bel/car (bel/cdr (bel/cdr (bel/cddr value)))))
    (bel/xar text \x)
    (bel/number value)))
=> nil
```

```rbel example=exact-integer-21
(let digits (list \1 \2)
  (bel/xdr (bel/cdr digits) digits)
  (bel/number (list 'lit 'num 'foreign 'integer (list 'foreign-integer digits))))
=> nil
```

## Preserve equality and printing behavior

The existing equality function remains a primitive. Ordinary printing displays compact integers in decimal notation.

```rbel example=exact-integer-22
(list (type =) (bel/car =) (bel/cadr =) (bel/caddr =))
=> (pair lit prim =)
```

```rbel example=exact-integer-23
(let value (rbel/integer/from-text "9007199254740993")
  (to-text value))
=> "9007199254740993"
```
