# Software-backed Roller

Roller provides a `roll--die` action for coworkers that need a random die
roll or a repeatable result for an example. A caller supplies the number of
sides and can add a seed to reproduce a roll.

## What can a caller ask for?

The input declaration requires at least one side. An optional seed must be a
nonnegative integer. The validator and the model-facing tool schema use the
same declaration.

```rbel code=roller-input
(namespace roller)
(require "~@/areas/rbel/json-schema.rbel.md")

(set roll-input
  '((sides (integer) (required) (minimum 1))
    (seed  (integer)            (minimum 0))))

(define-function roll-input-valid (input)
  (json-schema/integer-record-valid roll-input input))
(export roll-input-valid)
```

An unseeded d6 request is valid. A seed of zero is valid too. An explicit
`nil` seed fails the integer check, and a die with zero sides fails the minimum.

```rbel example=roller-input
(roller/roll-input-valid '((sides 6)))
=> t

(roller/roll-input-valid '((sides 6) (seed 0)))
=> t

(roller/roll-input-valid '((sides 6) (seed nil)))
=> nil

(roller/roll-input-valid '((sides 0) (seed 7)))
=> nil
```

## What makes a result valid?

The result must fit the original request. Its value must be at most
`sides` and, with a seed, equal `1 + (seed modulo sides)`.

```rbel code=roller-result-check
(define-function valid-roll-for-request (input result)
  (bel/with (value (record/get result 'value)
         sides (record/get input 'sides)
         seed (record/get input 'seed))
    (and (<= value sides)
         (or (not seed) (= value (+ 1 (mod seed sides)))))))
```

The output declaration requires one integer `value` of at least 1 and
attaches the request-dependent check. The shared validator runs the check
after validating the fields.

```rbel code=roller-output
(set roll-output
  (list '(fields ((value (integer) (required) (minimum 1))))
        (list 'check valid-roll-for-request)))

(define-function roll-output-valid (input result)
  (json-schema/integer-record-output-valid roll-output input result))
(export roll-output-valid)
```

With seed 7 and 20 sides, 8 is valid and 9 fails the seeded check. An
unseeded d6 still rejects a missing value or a value above 6.

```rbel example=roller-output
(roller/roll-output-valid '((sides 20) (seed 7)) '((value 8)))
=> t

(roller/roll-output-valid '((sides 20) (seed 7)) '((value 9)))
=> nil

(roller/roll-output-valid '((sides 6)) nil)
=> nil

(roller/roll-output-valid '((sides 6)) '((value 7)))
=> nil
```

The action contract gives CWR the `roll--die` capability, input declaration,
output declaration, and both validators.

```rbel code=roller-contract
(set roll-contract
  (list '(capability roll--die)
        (list 'input roll-input)
        (list 'output roll-output)
        (list 'input_valid roll-input-valid)
        (list 'output_valid roll-output-valid)))
(export roll-contract)
```

## How does Roller produce the value?

Roller computes the repeatable value when the caller supplies a seed.
Otherwise, Bel's `rand` draws uniformly below the number of sides, and
Roller adds 1 to put the result in the die's range.

```rbel code=roller-action
(define-function roll-action (session invocation input)
  (bel/with (sides (record/get input 'sides) seed (record/get input 'seed))
    (list (list 'value (+ 1 (if seed (mod seed sides) (bel/rand sides)))))))
(export roll-action)
```

A seeded d20 returns 8 with seed 7. A one-sided die always returns 1, so it
gives a repeatable example of the unseeded path. An unseeded d6 can return
any value accepted by the output validator.

```rbel example=roller-action
(roller/roll-action nil nil '((sides 20) (seed 7)))
=> ((value 8))

(roller/roll-action nil nil '((sides 6) (seed 11)))
=> ((value 6))

(roller/roll-action nil nil '((sides 1)))
=> ((value 1))

(roller/roll-output-valid '((sides 6)) (roller/roll-action nil nil '((sides 6))))
=> t
```
