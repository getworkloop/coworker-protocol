# Sharing numeric components

Changing a component through an alias must affect the original number.
Check identity as well as value, since copying a pair can hide a lost write.

```rbel example=public-number-rejects-cyclic-exact-component-text
(let x (+ (rbel/decimal/from-text "0.5") 0)
  (let digits (bel/cadr (bel/cadr (bel/car (bel/cdr (bel/cdr (bel/cdr (bel/cdr x)))))))
    (bel/xdr digits digits)
    (let result (bel/number x) (bel/xdr digits nil) (bel/no result))))
=> t
```

Reading the real part preserves trailing zeros until a mutation changes the value.

```rbel example=compact-number-parts-remain-live-and-preserve-decimal-spelling
(let x (rbel/decimal/from-text "0.50")
  (let real (bel/numr x)
    (if
      (and (bel/id real (bel/numr x)) (= (rbel/decimal/to-text x) "0.50"))
      (do
        (bel/xar real '-)
        (and
          (= x (rbel/decimal/from-text "-0.5"))
          (= (rbel/decimal/to-text x) "-0.5")))
      nil)))
=> t
```

Editing an integer through its real component changes its printed digits.

```rbel example=compact-integer-parts-are-live
(let x (rbel/integer/from-text "1000")
  (let real (bel/numr x)
    (if
      (bel/id real (bel/numr x))
      (do
        (bel/xar real '-)
        (and
          (= x (rbel/integer/from-text "-1000"))
          (= (rbel/integer/to-text x) "-1000")))
      nil)))
=> t
```

A two-item length has a fresh first digit and shares its last digit with
`bel/i1`. Check identity without editing the shared cell. An edit there
would also change the unit used by other numbers.

```rbel example=list-length-shares-the-unit-tail
(let digits (second (bel/numr (length '(a b))))
  (let other (second (bel/numr (length '(x y))))
    (list (identical? digits other)
          (identical? (drop digits 1) bel/i1)
          (identical? (drop other 1) bel/i1))))
=> (nil t t)
```

Each conversion of a list length returns fresh text. Editing the numerator
changes the next conversion and leaves both earlier strings intact.

```rbel example=list-length-text-reflects-live-digits
(let n (length (second (bel/numr (rbel/integer/from-text "1025"))))
  (let first-text (rbel/integer/to-text n)
    (bel/xar first-text \9)
    (let next-text (rbel/integer/to-text n)
      (bel/xdr (second (bel/numr n)) nil)
      (list first-text next-text (rbel/integer/to-text n)))))
=> ("9025" "1025" "1")
```

Editing the imaginary component changes the number and prevents decimal rendering.

```rbel example=compact-imaginary-part-is-live
(let x (rbel/decimal/from-text "0.5")
  (let imaginary (bel/numi x)
    (bel/xar (bel/cdr imaginary) bel/i1)
    (and
      (= (bel/ipart x) 1)
      (= (bel/rpart x) (/ 1 2))
      (bel/id (bel/onerr 'not-decimal (rbel/decimal/to-text x)) 'not-decimal))))
=> t
```

Mutating a value returned by rpart or ipart updates the original complex number.

```rbel example=real-and-imaginary-parts-share-the-original-components
(let x (rbel/decimal/from-text "0.5")
  (let y (bel/rpart x) (bel/xar (bel/numr y) '-) (= x (rbel/decimal/from-text "-0.5"))))
=> t

(let x
  (* (rbel/decimal/from-text "0.5") (bel/litnum bel/srone bel/srone))
  (let y (bel/ipart x) (bel/xar (bel/numr y) '-) (= (bel/ipart x) (rbel/decimal/from-text "-0.5"))))
=> t
```

Mutating the denominator through an absolute value changes the original number.

```rbel example=absolute-value-preserves-component-sharing
(let x (/ -1 2) (let y (abs x) (bel/xar (bel/cddr (bel/numr y)) bel/i1) (= x -1)))
=> t

(let x (rbel/decimal/from-text "-0.5")
  (let y (abs x) (bel/xar (bel/cddr (bel/numr y)) bel/i1) (= x -1)))
=> t

(let x (rbel/decimal/from-text "-0.50")
  (let y (abs x) (bel/numr y) (= (rbel/decimal/to-text x) "-0.50")))
=> t
```

Negation and repeated absolute values keep shared numeric components live.

```rbel example=inverse-and-chained-absolute-values-preserve-shared-parts
(let x (rbel/decimal/from-text "-0.5")
  (let y (bel/inv x)
    (let n (bel/cadr (bel/numr y))
      (bel/xdr n (list 't))
      (and (bel/id n (bel/cadr (bel/numr x))) (= (bel/len (bel/cadr (bel/numr x))) 2)))))
=> t

(let x (rbel/decimal/from-text "-0.5")
  (let y (- x) (let n (bel/cadr (bel/numr y)) (bel/xdr n (list 't)) (bel/id n (bel/cadr (bel/numr x))))))
=> t

(let x (rbel/decimal/from-text "-0.5")
  (let y (abs x) (let z (abs y) (bel/xar (bel/cddr (bel/numr x)) bel/i1) (and (= y 1) (= z 1)))))
=> t
```

Adding zero or multiplying by one preserves the numerator's identity.

```rbel example=arithmetic-identity-results-preserve-shared-numerators
(let x (rbel/decimal/from-text "0.5")
  (let y (+ x 0) (bel/id (bel/cadr (bel/numr x)) (bel/cadr (bel/numr y)))))
=> t

(let x (rbel/decimal/from-text "0.5")
  (let y (* x 1) (bel/id (bel/cadr (bel/numr x)) (bel/cadr (bel/numr y)))))
=> t

(let x (rbel/decimal/from-text "0.5")
  (let y (- x 0) (bel/id (bel/cadr (bel/numr x)) (bel/cadr (bel/numr y)))))
=> t

(let x (rbel/decimal/from-text "0.5")
  (let y (/ x 1) (bel/id (bel/cadr (bel/numr x)) (bel/cadr (bel/numr y)))))
=> t

(let x (/ 1 2)
  (let y (+ x (rbel/decimal/from-text "0.0")) (bel/id (bel/cadr (bel/numr x)) (bel/cadr (bel/numr y)))))
=> t

(let x (bel/litnum (list '+ bel/i2 (list 't 't 't 't)))
  (= (+ x (rbel/decimal/from-text "0.0")) (rbel/decimal/from-text "0.5")))
=> t
```
