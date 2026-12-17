# Arithmetic follows live bindings

Replace one operation at a time and observe the result through another
public operation. Each example restores the binding it replaced.
`rbel test` starts a fresh evaluator for each named case.

```rbel example=public-exact-arithmetic-observes-rebound-addition
(let saved +
  (let result
    (do (set + (fn args 'custom)) (bel/id (+ (rbel/decimal/from-text "0.5") 1) 'custom))
    (set + saved)
    result))
=> t
```

Flooring a compact decimal uses the current integer division function.

```rbel example=exact-floor-observes-rebound-integer-division
(let saved bel/i/
  (let result
    (do
      (set bel/i/ (fn (a b) (list (list 't 't 't) bel/i0)))
      (= (floor (rbel/decimal/from-text "0.5")) 3))
    (set bel/i/ saved)
    result))
=> t
```

Changing integer comparison changes the ordering of a decimal and an integer.

```rbel example=exact-ordering-observes-rebound-integer-comparison
(let saved bel/i<
  (let result
    (let x (rbel/decimal/from-text "0.5") (set bel/i< (fn (a b) nil)) (bel/no (< x 1)))
    (set bel/i< saved)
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
(let saved bel/int
  (let result
    (let x (rbel/integer/from-text "1000") (set bel/int (fn (n) nil)) (bel/no (bel/whole x)))
    (set bel/int saved)
    result))
=> t
```

Sign predicates on compact numbers respect replacement comparisons and handlers.

```rbel example=compact-sign-predicates-observe-public-comparison
(let saved >
  (let result
    (let x (rbel/decimal/from-text "2")
      (set > (fn args nil))
      (and (bel/no (bel/pint 2)) (bel/no (bel/pint x))))
    (set > saved)
    result))
=> t

(let saved <
  (let result
    (let x (rbel/decimal/from-text "2")
      (set < (fn args t))
      (and (bel/no (bel/whole 2)) (bel/no (bel/whole x))))
    (set < saved)
    result))
=> t

(let saved bel/comfns
  (let result
    (let x (rbel/decimal/from-text "2")
      (bel/com (fn (v) (bel/number v)) (fn (a b) nil))
      (and (bel/no (bel/pint 2)) (bel/no (bel/pint x))))
    (set bel/comfns saved)
    result))
=> t
```

Replacing complex addition changes the sum of a decimal and an integer.

```rbel example=exact-addition-observes-rebound-complex-addition
(let saved bel/c+
  (let result
    (do
      (set bel/c+ (fn (a b) (list bel/srzero bel/srzero)))
      (= (+ (rbel/decimal/from-text "0.5") 1) 0))
    (set bel/c+ saved)
    result))
=> t
```

Custom complex addition receives the ordinary fractional representation of a decimal.

```rbel example=rebound-complex-addition-receives-ordinary-components
(let saved bel/c+
  (let result
    (do
      (set
        bel/c+
        (fn (a b)
          (if (= a (bel/cddr (/ 1 2))) (list bel/srone bel/srzero) (list bel/srzero bel/srzero))))
      (= (+ (rbel/decimal/from-text "0.5") 1) 1))
    (set bel/c+ saved)
    result))
=> t
```

A newly installed comparison handler takes effect even after an earlier lookup.

```rbel example=exact-comparison-observes-new-comparison-handlers
(let saved bel/comfns
  (let result
    (let x (rbel/decimal/from-text "0.5")
      (if (< x 1) (do (bel/com (fn (v) (bel/number v)) (fn (a b) nil)) (bel/no (< x 1))) nil))
    (set bel/comfns saved)
    result))
=> t
```
