# Arithmetic follows live bindings

Replace one operation at a time and observe the result through another
public operation. Each example restores the binding it replaced. The native
runner also starts a fresh evaluator for each named case.

```rbel example=public-exact-arithmetic-observes-rebound-addition
(let saved +
  (let result
    (do (set + (fn args 'custom)) (id (+ (rbel/decimal/from-text "0.5") 1) 'custom))
    (set + saved)
    result))
=> t
```

Flooring a compact decimal uses the current integer division function.

```rbel example=exact-floor-observes-rebound-integer-division
(let saved i/
  (let result
    (do
      (set i/ (fn (a b) (list (list 't 't 't) i0)))
      (= (floor (rbel/decimal/from-text "0.5")) 3))
    (set i/ saved)
    result))
=> t
```

Changing integer comparison changes the ordering of a decimal and an integer.

```rbel example=exact-ordering-observes-rebound-integer-comparison
(let saved i<
  (let result
    (let x (rbel/decimal/from-text "0.5") (set i< (fn (a b) nil)) (no (< x 1)))
    (set i< saved)
    result))
=> t
```

Subtracting an integer from a compact decimal uses the current addition function.

```rbel example=exact-subtraction-observes-rebound-addition
(let saved +
  (let result
    (do (set + (fn args 0)) (= (- (rbel/decimal/from-text "0.5") 1) 0))
    (set + saved)
    result))
=> t
```

Replacing the integer predicate changes whether a compact value counts as whole.

```rbel example=compact-whole-observes-rebound-integer-predicate
(let saved int
  (let result
    (let x (rbel/integer/from-text "1000") (set int (fn (n) nil)) (no (whole x)))
    (set int saved)
    result))
=> t
```

Sign predicates on compact numbers respect replacement comparisons and handlers.

```rbel example=compact-sign-predicates-observe-public-comparison
(let saved >
  (let result
    (let x (rbel/decimal/from-text "2")
      (set > (fn args nil))
      (and (no (pint 2)) (no (pint x))))
    (set > saved)
    result))
=> t

(let saved <
  (let result
    (let x (rbel/decimal/from-text "2")
      (set < (fn args t))
      (and (no (whole 2)) (no (whole x))))
    (set < saved)
    result))
=> t

(let saved comfns
  (let result
    (let x (rbel/decimal/from-text "2")
      (com (fn (v) (number v)) (fn (a b) nil))
      (and (no (pint 2)) (no (pint x))))
    (set comfns saved)
    result))
=> t
```

Replacing complex addition changes the sum of a decimal and an integer.

```rbel example=exact-addition-observes-rebound-complex-addition
(let saved c+
  (let result
    (do
      (set c+ (fn (a b) (list srzero srzero)))
      (= (+ (rbel/decimal/from-text "0.5") 1) 0))
    (set c+ saved)
    result))
=> t
```

Custom complex addition receives the ordinary fractional representation of a decimal.

```rbel example=rebound-complex-addition-receives-ordinary-components
(let saved c+
  (let result
    (do
      (set
        c+
        (fn (a b)
          (if (= a (cddr (/ 1 2))) (list srone srzero) (list srzero srzero))))
      (= (+ (rbel/decimal/from-text "0.5") 1) 1))
    (set c+ saved)
    result))
=> t
```

A newly installed comparison handler takes effect even after an earlier lookup.

```rbel example=exact-comparison-observes-new-comparison-handlers
(let saved comfns
  (let result
    (let x (rbel/decimal/from-text "0.5")
      (if (< x 1) (do (com (fn (v) (number v)) (fn (a b) nil)) (no (< x 1))) nil))
    (set comfns saved)
    result))
=> t
```
