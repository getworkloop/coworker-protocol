# Roller arithmetic phase probes

Prepare the operands and ratio before timing their public operations.

```rbel code
(set bench-sides 20 bench-seed 7 bench-roll-ratio (/ 7 20))
```

```rbel id=roller-mod example
(mod bench-seed bench-sides)
=> (lit num (+ (t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=roller-floor example
(floor bench-roll-ratio)
=> (lit num (+ nil (t)) (+ nil (t)))
```

```rbel id=roller-divide example
(/ bench-seed bench-sides)
=> (lit num (+ (t t t t t t t) (t t t t t t t t t t t t t t t t t t t t)) (+ nil (t)))
```
