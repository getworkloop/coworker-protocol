# Single-list mapping and its end test

A single-list map checks a one-element argument list for exhaustion.
Measure both the prepared closure and the public call at one and eight
items. The repeated end test is a separate stress measurement.

```rbel id=repeat-end-test-one example timing=closure calls=8000
((rbel-closure (f xs) (some f xs)) no (quote ((a))))
=> nil
```

```rbel id=repeat-runtime-map-one example timing=closure calls=1000
((rbel-closure (f xs) (map f xs)) car (quote ((a))))
=> (a)
```

```rbel id=repeat-runtime-map-eight example timing=closure calls=1000
((rbel-closure (f xs) (map f xs)) car (quote ((a) (b) (c) (d) (e) (f) (g) (h))))
=> (a b c d e f g h)
```

```rbel id=repeat-public-map-one example calls=1000
(map car '((a)))
=> (a)
```

```rbel id=repeat-public-map-eight example calls=1000
(map car '((a) (b) (c) (d) (e) (f) (g) (h)))
=> (a b c d e f g h)
```
