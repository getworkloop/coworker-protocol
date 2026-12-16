# Exact values across representations

Each example starts with ordinary Bel values, compact integers or finite
decimals. A true comparison must survive conversion between representations.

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

(if (real (/ (rbel/decimal/from-text "1") 3)) t nil)
=> t

(= (rpart (rbel/decimal/from-text "0.5")) (/ 1 2))
=> t

(= (ipart (rbel/integer/from-text "1000")) 0)
=> t

(= (prs (/ (rbel/decimal/from-text "1") 3)) "1/3")
=> t

(if (int (+ (rbel/integer/from-text "1000") 1)) t nil)
=> t

(if (whole (rbel/integer/from-text "1000")) t nil)
=> t

(no (pint (- (rbel/integer/from-text "1000"))))
=> t

(= (numr (rbel/decimal/from-text "0.5")) (list '+ i1 i2))
=> t

(= (rbel/integer/to-text (+ (rbel/integer/from-text "1000") 1)) "1001")
=> t

(= (rbel/integer/to-text (rbel/decimal/from-text "1.0")) "1")
=> t

(=
  (* (rbel/decimal/from-text "0.5") (litnum srone srone))
  (litnum (list '+ i1 i2) (list '+ i1 i2)))
=> t

(let z
  (* (rbel/decimal/from-text "0.5") (litnum srone srone))
  (id (onerr 'not-real (floor z)) 'not-real))
=> t

(= (abs (rbel/decimal/from-text "-0.5")) (/ 1 2))
=> t

(= (inv (rbel/decimal/from-text "0.5")) (rbel/decimal/from-text "-0.5"))
=> t

(= (recip (rbel/decimal/from-text "0.5")) 2)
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
    (mem x (list (rbel/decimal/from-text "1.5")))
    (id (bel/cadr (get x (list (list (rbel/decimal/from-text "1.5") 'found)))) 'found)))
=> t

(id (onerr 'zero (/ (rbel/decimal/from-text "0.5") 0)) 'zero)
=> t
```

Decimal equality works across fractions, lists and table keys and rejects malformed input.

```rbel example=experimental-decimal-public-equality
(if (number (rbel/decimal/from-text "0.5")) t nil)
=> t

(= (rbel/decimal/to-text (rbel/decimal/from-text "1e-8")) "1e-8")
=> t

(= (+ (rbel/decimal/from-text "0.5") 1) (rbel/decimal/from-text "1.5"))
=> t

(let f (fn (x) (+ x 1))
  (= (f (rbel/decimal/from-text "0.5")) (rbel/decimal/from-text "1.5")))
=> t

(let text (list \1)
  (xdr text text)
  (no (number (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal text)))))
=> t

(= (prs (rbel/decimal/from-text "0.5")) "1/2")
=> t

(= (prs (list 'outer (rbel/decimal/from-text "0.5"))) "(outer 1/2)")
=> t

(id (onerr 'invalid (rbel/decimal/from-text "1e+")) 'invalid)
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
  (mem
    (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal "0.5"))
    (list (/ 1 2)))
  t
  nil)
=> t

(id
  (bel/cadr
    (get
      (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal "0.5"))
      (list (list (/ 1 2) 'found))))
  'found)
=> t

(no (= (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal "0.5")) (/ 1 3)))
=> t
```
