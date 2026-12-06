# Software-backed Roller

Roller's `roll--die` action requires a positive integer number of sides and
accepts an optional nonnegative integer seed. A seeded roll returns
`1 + (seed modulo sides)`. An unseeded roll uses Bel's `rand` to choose a
value uniformly from 1 through the number of sides.

```rbel code=roller-action
(def roller/roll-input-valid (input)
  (and (proper input)
       (all (fn (entry) (and (proper entry) (= 2 (len entry)))) input)
       (int (std/field input 'sides)) (< 0 (std/field input 'sides))
       (or (= 1 (len input))
           (and (= 2 (len input))
                (int (std/field input 'seed)) (<= 0 (std/field input 'seed))))))

(def roller/roll-output-valid (input result)
  (and (proper result) (= 1 (len result))
       (proper (car result)) (= 2 (len (car result)))
       (int (std/field result 'value))
       (<= 1 (std/field result 'value) (std/field input 'sides))
       (or (no (std/field input 'seed))
           (= (std/field result 'value)
              (+ 1 (mod (std/field input 'seed) (std/field input 'sides)))))))

(set roller/roll-contract
  (list '(capability roll--die)
        (list 'input_valid roller/roll-input-valid)
        (list 'output_valid roller/roll-output-valid)))

(def roller/roll-action (session invocation input)
  (with (sides (std/field input 'sides) seed (std/field input 'seed))
    (list (list 'value (+ 1 (if seed (mod seed sides) (rand sides)))))))
```

```rbel example=roller-action
(roller/roll-action nil nil '((sides 20) (seed 7)))
=> ((value 8))

(roller/roll-action nil nil '((sides 6) (seed 11)))
=> ((value 6))

(roller/roll-input-valid '((sides 0) (seed 7)))
=> nil
```

```rbel example=unseeded-roll
(roller/roll-input-valid '((sides 6)))
=> t

(roller/roll-input-valid '((sides 6) (seed nil)))
=> nil

(roller/roll-input-valid '((sides 6) (seed 0)))
=> t

(roller/roll-action nil nil '((sides 1)))
=> ((value 1))

(roller/roll-output-valid '((sides 6)) (roller/roll-action nil nil '((sides 6))))
=> t
```
