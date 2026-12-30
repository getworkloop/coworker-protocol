# Exact values across representations

How can a finite decimal and a fraction give an exact answer together?
Start with `0.5`. Adding one third should give five sixths. Dividing
one by three and multiplying by three should recover one exactly.

The first group mixes Bel numbers, compact integers and finite
decimals. For rounding, compare the floor and ceiling of `-0.5`. The
last example in this group checks that dividing by zero still raises
an error.

```rbel example=public-exact-arithmetic-combines-representations
(= (+ (rbel/integer/from-text "1000") 1) (rbel/integer/from-text "1001"))
=> t

(= (- (rbel/integer/from-text "1000") 1001) -1)
=> t

(= (* (rbel/decimal/from-text "0.5") 3) (rbel/decimal/from-text "1.5"))
=> t

(= (/ (rbel/decimal/from-text "1") 3) (/ 1 3))
=> t

(= (* (/ (rbel/decimal/from-text "1") 3) 3) 1)
=> t

(= (+ (rbel/decimal/from-text "0.5") (/ 1 3)) (/ 5 6))
=> t

(= (- (rbel/decimal/from-text "0.5")) (rbel/decimal/from-text "-0.5"))
=> t

(< (rbel/decimal/from-text "0.5") 1)
=> t

(> (rbel/integer/from-text "1000") 999)
=> t

(if (bel/real (/ (rbel/decimal/from-text "1") 3)) t nil)
=> t

(= (bel/rpart (rbel/decimal/from-text "0.5")) (/ 1 2))
=> t

(= (bel/ipart (rbel/integer/from-text "1000")) 0)
=> t

(= (bel/prs (/ (rbel/decimal/from-text "1") 3)) "1/3")
=> t

(if (bel/int (+ (rbel/integer/from-text "1000") 1)) t nil)
=> t

(if (bel/whole (rbel/integer/from-text "1000")) t nil)
=> t

(bel/no (bel/pint (- (rbel/integer/from-text "1000"))))
=> t

(= (bel/numr (rbel/decimal/from-text "0.5")) (list '+ bel/i1 bel/i2))
=> t

(= (rbel/integer/to-text (+ (rbel/integer/from-text "1000") 1)) "1001")
=> t

(= (rbel/integer/to-text (rbel/decimal/from-text "1.0")) "1")
=> t

(=
  (* (rbel/decimal/from-text "0.5") (bel/litnum bel/srone bel/srone))
  (bel/litnum (list '+ bel/i1 bel/i2) (list '+ bel/i1 bel/i2)))
=> t

(let z
  (* (rbel/decimal/from-text "0.5") (bel/litnum bel/srone bel/srone))
  (bel/id (bel/onerr 'not-real (floor z)) 'not-real))
=> t

(= (abs (rbel/decimal/from-text "-0.5")) (/ 1 2))
=> t

(= (bel/inv (rbel/decimal/from-text "0.5")) (rbel/decimal/from-text "-0.5"))
=> t

(= (bel/recip (rbel/decimal/from-text "0.5")) 2)
=> t

(= (floor (rbel/decimal/from-text "-0.5")) -1)
=> t

(= (ceil (rbel/decimal/from-text "-0.5")) 0)
=> t

(= (mod (rbel/integer/from-text "1000") 3) 1)
=> t

(= (round (rbel/decimal/from-text "2.5")) 2)
=> t

(=
  (+ (rbel/decimal/from-text "1e20") 1)
  (rbel/integer/from-text "100000000000000000001"))
=> t

(=
  (bel/map
    (fn (x) (+ x 1))
    (list (rbel/decimal/from-text "0.5") (rbel/decimal/from-text "1.5")))
  (list (rbel/decimal/from-text "1.5") (rbel/decimal/from-text "2.5")))
=> t

(let x (+ (rbel/decimal/from-text "0.5") 1)
  (and
    (bel/mem x (list (rbel/decimal/from-text "1.5")))
    (bel/id (bel/cadr (get x (list (list (rbel/decimal/from-text "1.5") 'found)))) 'found)))
=> t

(bel/id (bel/onerr 'zero (/ (rbel/decimal/from-text "0.5") 0)) 'zero)
=> t
```

Decimal equality works across fractions, lists and table keys and rejects malformed input.

```rbel example=experimental-decimal-public-equality
(if (bel/number (rbel/decimal/from-text "0.5")) t nil)
=> t

(= (rbel/decimal/to-text (rbel/decimal/from-text "1e-8")) "1e-8")
=> t

(= (+ (rbel/decimal/from-text "0.5") 1) (rbel/decimal/from-text "1.5"))
=> t

(let f (fn (x) (+ x 1))
  (= (f (rbel/decimal/from-text "0.5")) (rbel/decimal/from-text "1.5")))
=> t

(let text (list \1)
  (bel/xdr text text)
  (bel/no (bel/number (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal text)))))
=> t

(= (bel/prs (rbel/decimal/from-text "0.5")) "1/2")
=> t

(= (bel/prs (list 'outer (rbel/decimal/from-text "0.5"))) "(outer 1/2)")
=> t

(bel/id (bel/onerr 'invalid (rbel/decimal/from-text "1e+")) 'invalid)
=> t

(= (list (rbel/decimal/from-text "0.5")) (list (/ 1 2)))
=> t

(= (rbel/decimal/from-text "0.5") (/ 1 2) (rbel/decimal/from-text "5e-1"))
=> t

(= (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal "0.5")) (/ 1 2))
=> t

(=
  (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal "1e-8"))
  (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal "0.00000001")))
=> t

(=
  (list
    'lit
    'num
    'foreign
    'decimal
    (list 'foreign-decimal "10e999999999999999999999"))
  (list
    'lit
    'num
    'foreign
    'decimal
    (list 'foreign-decimal "1e1000000000000000000000")))
=> t

(=
  (list
    'lit
    'num
    'foreign
    'decimal
    (list 'foreign-decimal "-0e99999999999999999999"))
  0)
=> t

(=
  (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal "1000.0"))
  (rbel/integer/from-text "1000"))
=> t

(if
  (bel/mem
    (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal "0.5"))
    (list (/ 1 2)))
  t
  nil)
=> t

(bel/id
  (bel/cadr
    (get
      (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal "0.5"))
      (list (list (/ 1 2) 'found))))
  'found)
=> t

(bel/no (= (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal "0.5")) (/ 1 3)))
=> t
```

## Read large decimal integers directly

Whole decimal literals use the same compact form as integers read from
text once their magnitude reaches 1,000. Leading zeros and an optional
sign do not count toward that boundary.

```rbel example=large-integer-literals
20270101
=> 20270101

(= 20270101 20270101)
=> t

(= '(message 20270101) (list 'message (rbel/integer/from-text "20270101")))
=> t

(list (rbel/integer/compact? 00999) (rbel/integer/compact? +001000))
=> (nil t)

(rbel/integer/to-text -0020270101)
=> "-20270101"

(rbel/integer/to-text (+ 9007199254740993 1))
=> "9007199254740994"

(symbol? '20270101x)
=> t
```

A googol has 101 decimal digits. Adding one must preserve the units digit.

```rbel example=googol-literal
(let googol 10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000
  (rbel/integer/to-text (+ googol 1)))
=> "10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001"
```
