# Sharing numeric components

Changing a component through an alias must affect the original number.
Check identity as well as value, since copying a pair can hide a lost write.

```rbel example=public-number-rejects-cyclic-exact-component-text
(let x (+ (rbel/decimal/from-text "0.5") 0)
  (let digits (bel/cadr (bel/cadr (bel/car (bel/cdr (bel/cdr (bel/cdr (bel/cdr x)))))))
    (xdr digits digits)
    (let result (number x) (xdr digits nil) (no result))))
=> t
```

Reading the real part preserves trailing zeros until a mutation changes the value.

```rbel example=compact-number-parts-remain-live-and-preserve-decimal-spelling
(let x (rbel/decimal/from-text "0.50")
  (let real (numr x)
    (if
      (and (id real (numr x)) (= (rbel/decimal/to-text x) "0.50"))
      (do
        (xar real '-)
        (and
          (= x (rbel/decimal/from-text "-0.5"))
          (= (rbel/decimal/to-text x) "-0.5")))
      nil)))
=> t
```

Editing an integer through its real component changes its printed digits.

```rbel example=compact-integer-parts-are-live
(let x (rbel/integer/from-text "1000")
  (let real (numr x)
    (if
      (id real (numr x))
      (do
        (xar real '-)
        (and
          (= x (rbel/integer/from-text "-1000"))
          (= (rbel/integer/to-text x) "-1000")))
      nil)))
=> t
```

Editing the imaginary component changes the number and prevents decimal rendering.

```rbel example=compact-imaginary-part-is-live
(let x (rbel/decimal/from-text "0.5")
  (let imaginary (numi x)
    (xar (bel/cdr imaginary) i1)
    (and
      (= (ipart x) 1)
      (= (rpart x) (/ 1 2))
      (id (onerr 'not-decimal (rbel/decimal/to-text x)) 'not-decimal))))
=> t
```

Mutating a value returned by rpart or ipart updates the original complex number.

```rbel example=real-and-imaginary-parts-share-the-original-components
(let x (rbel/decimal/from-text "0.5")
  (let y (rpart x) (xar (numr y) '-) (= x (rbel/decimal/from-text "-0.5"))))
=> t

(let x
  (* (rbel/decimal/from-text "0.5") (litnum srone srone))
  (let y (ipart x) (xar (numr y) '-) (= (ipart x) (rbel/decimal/from-text "-0.5"))))
=> t
```

Mutating the denominator through an absolute value changes the original number.

```rbel example=absolute-value-preserves-component-sharing
(let x (/ -1 2) (let y (abs x) (xar (bel/cddr (numr y)) i1) (= x -1)))
=> t

(let x (rbel/decimal/from-text "-0.5")
  (let y (abs x) (xar (bel/cddr (numr y)) i1) (= x -1)))
=> t

(let x (rbel/decimal/from-text "-0.50")
  (let y (abs x) (numr y) (= (rbel/decimal/to-text x) "-0.50")))
=> t
```

Negation and repeated absolute values keep shared numeric components live.

```rbel example=inverse-and-chained-absolute-values-preserve-shared-parts
(let x (rbel/decimal/from-text "-0.5")
  (let y (inv x)
    (let n (bel/cadr (numr y))
      (xdr n (list 't))
      (and (id n (bel/cadr (numr x))) (= (bel/len (bel/cadr (numr x))) 2)))))
=> t

(let x (rbel/decimal/from-text "-0.5")
  (let y (- x) (let n (bel/cadr (numr y)) (xdr n (list 't)) (id n (bel/cadr (numr x))))))
=> t

(let x (rbel/decimal/from-text "-0.5")
  (let y (abs x) (let z (abs y) (xar (bel/cddr (numr x)) i1) (and (= y 1) (= z 1)))))
=> t
```

Adding zero or multiplying by one preserves the numerator's identity.

```rbel example=arithmetic-identity-results-preserve-shared-numerators
(let x (rbel/decimal/from-text "0.5")
  (let y (+ x 0) (id (bel/cadr (numr x)) (bel/cadr (numr y)))))
=> t

(let x (rbel/decimal/from-text "0.5")
  (let y (* x 1) (id (bel/cadr (numr x)) (bel/cadr (numr y)))))
=> t

(let x (rbel/decimal/from-text "0.5")
  (let y (- x 0) (id (bel/cadr (numr x)) (bel/cadr (numr y)))))
=> t

(let x (rbel/decimal/from-text "0.5")
  (let y (/ x 1) (id (bel/cadr (numr x)) (bel/cadr (numr y)))))
=> t

(let x (/ 1 2)
  (let y (+ x (rbel/decimal/from-text "0.0")) (id (bel/cadr (numr x)) (bel/cadr (numr y)))))
=> t

(let x (litnum (list '+ i2 (list 't 't 't 't)))
  (= (+ x (rbel/decimal/from-text "0.0")) (rbel/decimal/from-text "0.5")))
=> t
```
