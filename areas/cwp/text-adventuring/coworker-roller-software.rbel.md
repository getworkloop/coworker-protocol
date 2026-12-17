# Software-backed Roller

The berry-offer turn asks Roller for a d20 roll with seed 7. The deterministic
action computes 8 and runs through the shared runtime. The small fixture
function remains available for callers that need only the prepared value.

```rbel code=load-roller
(namespace text-adventuring)
(require "~@/areas/cwp/roller/pack.rbel.md")
```

```rbel code=roller-fixture-roll
(define-function roller-fixture-roll (sides seed)
  (if (= (list sides seed) '(20 7))
      8
      (error 'unsupported-fixture-roll)))
(export roller-fixture-roll)
```

```rbel example=roller-fixture-roll
(text-adventuring/roller-fixture-roll 20 7)
=> 8
```

## Shared dice definitions

The [Roller pack](../roller/pack.rbel.md) owns the reusable action contract and
software implementation. These names keep the existing adventure callers using
that same implementation.

```rbel code=adventure-roller-bindings
(set roll-input-valid roller/roll-input-valid)
(set roll-output-valid roller/roll-output-valid)
(set roll-contract roller/roll-contract)
(set roll-action roller/roll-action)
(export roll-input-valid)
(export roll-output-valid)
(export roll-contract)
(export roll-action)
```
