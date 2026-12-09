# Exact integers for interchange

RBel programs can carry signed integers as decimal text without building a unary
numerator. Use `rbel/integer/from-text` to create a number and
`rbel/integer/to-text` to recover its digits for interchange.

## Convert decimal text

The constructor accepts decimal digits with an optional minus sign. The text function returns canonical decimal text, and `number` recognizes the result.

```rbel example=exact-integer-1
(let value (rbel/integer/from-text "9007199254740993")
  (list (number value) (rbel/integer/to-text value)))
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
    (xar (cdr (cdr (cdr text))) \8)
    (rbel/integer/to-text value)))
=> "9007199254740993"
```

```rbel example=exact-integer-4
(let value (rbel/integer/from-text "-9007199254740993")
  (let text (rbel/integer/to-text value)
    (xar (cdr text) \8)
    (rbel/integer/to-text value)))
=> "-9007199254740993"
```

```rbel example=exact-integer-5
(let value (rbel/integer/from-text "9007199254740993")
  (no (id (rbel/integer/to-text value) (rbel/integer/to-text value))))
=> t
```

## Use ordinary and compact integers

Zero is canonicalized. Magnitudes below 1,000 use ordinary Bel integers; larger values use a compact representation. Arithmetic on a compact integer signals an error, and invalid decimal text is rejected.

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
(onerr 'unsupported (+ (rbel/integer/from-text "1000") 1))
=> unsupported
```

```rbel example=exact-integer-10
(onerr 'unsupported (+ (rbel/integer/from-text "9007199254740993") 1))
=> unsupported
```

```rbel example=exact-integer-11
(onerr 'invalid (rbel/integer/from-text "12.5"))
=> invalid
```

```rbel example=exact-integer-12
(let value (rbel/integer/from-text "-18446744073709551616000000000")
  (rbel/integer/to-text value))
=> "-18446744073709551616000000000"
```

## Compare and use integers in collections

Equality reports an unsupported operation if it reaches a compact integer. An earlier mismatch can settle the comparison without reaching it. Collection lookups follow the same comparison order.

```rbel example=exact-integer-13
(let value (list 'lit 'num 'foreign 'integer (list 'foreign-integer "42"))
  (onerr 'unsupported (= (list value) (list 42))))
=> unsupported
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
  (onerr 'unsupported (= 'first 'first value)))
=> unsupported
```

```rbel example=exact-integer-17
(let value (list 'lit 'num 'foreign 'integer (list 'foreign-integer "42"))
  (onerr 'unsupported (mem (list value) (list (list 42)))))
=> unsupported
```

```rbel example=exact-integer-18
(let value (list 'lit 'num 'foreign 'integer (list 'foreign-integer "42"))
  (onerr 'unsupported (get (list value) (list (list (list 42) 'found)))))
=> unsupported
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
  (let text (cadr (car (cdr (cdr (cddr value)))))
    (xar text \x)
    (number value)))
=> nil
```

```rbel example=exact-integer-21
(let digits (list \1 \2)
  (xdr (cdr digits) digits)
  (number (list 'lit 'num 'foreign 'integer (list 'foreign-integer digits))))
=> nil
```

## Preserve equality and printing behavior

The existing equality function remains a primitive. Ordinary printing cannot display a compact integer; extract its decimal text to send it to another system.

```rbel example=exact-integer-22
(list (type =) (car =) (cadr =) (caddr =))
=> (pair lit prim =)
```

```rbel example=exact-integer-23
(let value (rbel/integer/from-text "9007199254740993")
  (onerr 'unsupported (prs value)))
=> unsupported
```
