# Software-backed Roller

The berry-offer turn asks Roller for a d20 roll with seed 7. The deterministic
action below computes 8 and runs through the shared runtime. The small fixture
function remains available for callers that need only the prepared value.

```rbel code=roller-fixture-roll
(load "rbel.rbel.md")

(def text-adventuring/roller-fixture-roll (sides seed)
  (if (= (list sides seed) '(20 7))
      8
      (err 'unsupported-fixture-roll)))
```

```rbel example=roller-fixture-roll
(text-adventuring/roller-fixture-roll 20 7)
=> 8
```

## Deterministic dice action

The reusable action accepts a positive integer number of sides and a
nonnegative integer seed. Its repeatable value is `1 + (seed modulo sides)`.
This is a demonstration rule, not a random-number generator. The contract
checks the input shape and result; the handler computes the value.

```rbel code=roller-action
(def text-adventuring/roll-input-valid (input)
  (and (proper input) (= 2 (len input))
       (all (fn (entry) (and (proper entry) (= 2 (len entry)))) input)
       (int (std/field input 'sides)) (< 0 (std/field input 'sides))
       (int (std/field input 'seed)) (<= 0 (std/field input 'seed))))

(def text-adventuring/roll-output-valid (input result)
  (and (proper result) (= 1 (len result))
       (proper (car result)) (= 2 (len (car result)))
       (int (std/field result 'value))
       (<= 1 (std/field result 'value) (std/field input 'sides))
       (= (std/field result 'value)
          (+ 1 (mod (std/field input 'seed) (std/field input 'sides))))))

(set text-adventuring/roll-contract
  (list '(capability roll--die)
        (list 'input_valid text-adventuring/roll-input-valid)
        (list 'output_valid text-adventuring/roll-output-valid)))

(def text-adventuring/roll-action (session invocation input)
  (list (list 'value (+ 1 (mod (std/field input 'seed) (std/field input 'sides))))))
```

```rbel example=roller-action
(text-adventuring/roll-action nil nil '((sides 20) (seed 7)))
=> ((value 8))

(text-adventuring/roll-action nil nil '((sides 6) (seed 11)))
=> ((value 6))

(text-adventuring/roll-input-valid '((sides 0) (seed 7)))
=> nil
```
