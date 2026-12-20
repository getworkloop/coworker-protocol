# Numeric operations and live bindings

Can the evaluator reuse a comparison after the program changes how
numbers compare? Start with the ordinary order of negative, positive
and equal decimal values. The following examples replace comparison
functions and check that the next call observes each change.

```rbel example=decimal-order
(let x (rbel/decimal/from-text "-0.25")
  (let y (rbel/decimal/from-text "0.5")
    (list (< x y) (< y x) (< x x))))
=> (t nil nil)
```

Installing a comparison changes the next result.

```rbel example=decimal-custom-order
(let x (rbel/decimal/from-text "0.25")
  (let y (rbel/decimal/from-text "0.5")
    (< x y)
    (bel/com (fn (v) (bel/number v)) (fn (a b) nil))
    (< x y)))
=> nil
```

A global replacement of bin< changes decimal order.

```rbel example=decimal-global-less
(let x (rbel/decimal/from-text "0.25")
  (let y (rbel/decimal/from-text "0.5")
    (< x y)
    (set bel/bin< (fn args nil))
    (< x y)))
=> nil
```

A dynamic replacement of bin< changes decimal order.

```rbel example=decimal-dynamic-less
(let x (rbel/decimal/from-text "0.25")
  (let y (rbel/decimal/from-text "0.5")
    (< x y)
    (dyn bel/bin< (fn args nil) (< x y))))
=> nil
```

Comparison reports an exponent beyond the supported range.

```rbel example=decimal-order-limit
(bel/onerr 'limited (< (rbel/decimal/from-text "1e100001") (rbel/decimal/from-text "0.5")))
=> limited
```

A nonzero imaginary part makes a product complex.

```rbel example=real-components
(let x (* (rbel/decimal/from-text "0.5") (bel/litnum bel/srone bel/srone)) (list (bel/real (rbel/decimal/from-text "0.5")) (bel/real x)))
=> (t nil)
```

The real predicate reads the new imaginary component accessor.

```rbel example=real-global-imaginary
(let x (rbel/decimal/from-text "0.5")
  (bel/real x)
  (set bel/numi (fn (n) bel/srone)) (bel/real x))
=> nil
```

Replacing equality changes the zero check.

```rbel example=real-equality
(let x (rbel/decimal/from-text "0.5")
  (bel/real x)
  (set = (fn args nil)) (bel/onerr 'failed (bel/real x)))
=> nil
```

Replacing the shared zero changes the comparison.

```rbel example=real-zero
(let x (rbel/decimal/from-text "0.5")
  (bel/real x)
  (set bel/srzero (list '- (list t) (list t))) (bel/real x))
=> nil
```

The imaginary component accessor can be dynamically scoped.

```rbel example=real-dynamic-imaginary
(let x (rbel/decimal/from-text "0.5")
  (bel/real x)
  (dyn bel/numi (fn (n) bel/srone) (bel/real x)))
=> nil
```

The second call uses the replacement predicate.

```rbel example=real-replacement
(let x (rbel/decimal/from-text "0.5")
  (bel/real x)
  (set bel/real (fn (n) nil)) (bel/real x))
=> nil
```

Changing the real sign leaves the imaginary part zero.

```rbel example=real-mutated-sign
(let x (rbel/decimal/from-text "0.5")
  (bel/real x)
  (bel/xar (bel/numr x) '-) (bel/real x))
=> t
```

The real predicate reports an excessive exponent.

```rbel example=real-limit
(bel/onerr 'limited (bel/real (rbel/decimal/from-text "1e100001")))
=> limited
```

Floor rounds toward negative infinity. The remainder follows the divisor sign.

```rbel example=floor-and-mod
(list (floor 0) (floor 7/20) (floor 7/2) (floor -7/2) (floor -4))
=> ((lit num (+ nil (t)) (+ nil (t))) (lit num (+ nil (t)) (+ nil (t))) (lit num (+ (t t t) (t)) (+ nil (t))) (lit num (- (t t t t) (t)) (+ nil (t))) (lit num (- (t t t t) (t)) (+ nil (t))))

(list (= (mod 7 20) 7) (= (mod 17 3) 2) (= (mod -17 3) 1) (= (mod 17 -3) -1) (= (mod 7/2 3/2) 1/2))
=> (t t t t t)
```

Results have fresh numerators while sharing the expected unit tails and zero components.

```rbel example=floor-and-mod-sharing
(let x 7
  (let y (floor x)
    (list (bel/id (bel/cadr (bel/numr y)) (bel/cadr (bel/numr x)))
          (bel/id (bel/caddr (bel/numr y)) bel/i1)
          (bel/id (bel/numi y) bel/srzero))))
=> (nil t t)

(let y (floor -7/2) (bel/id (bel/cdr (bel/cdr (bel/cdr (bel/cadr (bel/numr y))))) bel/i1))
=> t

(let x 7
  (let y (mod x 20)
    (list (bel/id (bel/cadr (bel/numr y)) (bel/cadr (bel/numr x)))
          (bel/id (bel/cdr (bel/cdr (bel/cdr (bel/cdr (bel/cdr (bel/cdr (bel/cadr (bel/numr y)))))))) bel/i1)
          (bel/id (bel/caddr (bel/numr y)) bel/i1)
          (bel/id (bel/numi y) bel/srzero))))
=> (nil t t nil)
```

Each binary parse and random draw allocates a fresh imaginary component.

```rbel example=fresh-imaginary-parts
(let parse (fn () (bel/parsenum "0" '(t t)))
  (bel/id (bel/cadr (bel/cddr (parse))) (bel/cadr (bel/cddr (parse)))))
=> nil

(let draw (fn () (bel/rand (lit num (+ (t) (t)) (+ nil (t)))))
  (bel/id (bel/cadr (bel/cddr (draw))) (bel/cadr (bel/cddr (draw)))))
=> nil
```

A second parse at the same call site uses the replacement constructor.

```rbel example=binary-parser-rebinding
(let parse (fn () (bel/parsenum "0010" '(t t)))
  (list (parse) (do (def bel/buildnum args 'replacement) (parse))))
=> ((lit num (+ (t t) (t)) (+ nil (t))) replacement)
```

The same comparison reads the new comparison table on its next call.

```rbel example=rational-comparison-table
(let compare (fn () (> (lit num (+ (t t t) (t t t t)) (+ nil (t)))
                       (lit num (+ (t t) (t t t)) (+ nil (t)))))
  (list (compare)
        (do (set bel/comfns (list (bel/cons bel/real (fn (left right) nil))))
            (compare))))
=> (t nil)
```
