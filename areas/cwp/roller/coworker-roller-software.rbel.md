# Software-backed Roller

Roller's `roll--die` action accepts a positive integer number of sides and a
nonnegative integer seed. It returns `1 + (seed modulo sides)`, so callers can
repeat a roll and get the same value. The contract checks the inputs and result;
the software handler computes the value.

```rbel code=roller-action
(def roller/roll-input-valid (input)
  (and (proper input) (= 2 (len input))
       (all (fn (entry) (and (proper entry) (= 2 (len entry)))) input)
       (int (std/field input 'sides)) (< 0 (std/field input 'sides))
       (int (std/field input 'seed)) (<= 0 (std/field input 'seed))))

(def roller/roll-output-valid (input result)
  (and (proper result) (= 1 (len result))
       (proper (car result)) (= 2 (len (car result)))
       (int (std/field result 'value))
       (<= 1 (std/field result 'value) (std/field input 'sides))
       (= (std/field result 'value)
          (+ 1 (mod (std/field input 'seed) (std/field input 'sides))))))

(set roller/roll-contract
  (list '(capability roll--die)
        (list 'input_valid roller/roll-input-valid)
        (list 'output_valid roller/roll-output-valid)))

(def roller/roll-action (session invocation input)
  (list (list 'value (+ 1 (mod (std/field input 'seed) (std/field input 'sides))))))
```

```rbel example=roller-action
(roller/roll-action nil nil '((sides 20) (seed 7)))
=> ((value 8))

(roller/roll-action nil nil '((sides 6) (seed 11)))
=> ((value 6))

(roller/roll-input-valid '((sides 0) (seed 7)))
=> nil
```
