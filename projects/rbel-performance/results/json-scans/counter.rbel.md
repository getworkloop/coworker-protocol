# Isolate the operations inside a typed prefix traversal

Measure checked operations at the first counter value. Use the original
public comparator, type and arithmetic bindings. The final two probes keep
the same recursive call and vary the length of the input tail.

```rbel code
(set probe/thirty-two 32
     probe/one 1
     probe/minus-one -1
     probe/expected 31
     probe/zero 0
     probe/short (first 32 chars))
```

```rbel id=check-counter example calls=200
(whole probe/thirty-two)
=> t
```

```rbel id=compare-counter example calls=200
(= probe/thirty-two probe/zero)
=> nil
```

```rbel id=decrement-counter example calls=200
(= (- probe/thirty-two probe/one) probe/expected)
=> t
```

```rbel id=negative-counter example calls=200
(= (+ probe/thirty-two probe/minus-one) probe/expected)
=> t
```

```rbel id=take-short example calls=10
(= probe/short (first probe/thirty-two probe/short))
=> t
```

```rbel id=take-long example calls=10
(= probe/short (first probe/thirty-two chars))
=> t
```
