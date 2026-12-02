# Software-backed Roller

The berry-offer turn asks Roller for a d20 roll with seed 7. The fixture
returns the prepared value of 8 for that request without running dice math.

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
