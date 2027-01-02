# Optional binding behavior

An omitted argument and an explicit `nil` can produce the same
value. A default expression with a visible side effect reveals
whether it ran. Supplying a value should skip the default and
preserve the caller’s object.

```rbel id=implicit-default example
((fn (x (o y)) (list x y)) 'a)
=> (a nil)
```

```rbel id=supplied-nil example
((fn (x (o y)) (list x y)) 'a nil)
=> (a nil)
```

```rbel id=explicit-default-evaluation example
(let events (list nil) (list ((fn (x (o y (do (bel/xar events 'default) x))) y) 'a) (bel/car events)))
=> (a default)
```

```rbel id=supplied-value-identity example
(let shared (list 'a) (bel/id shared ((fn (x (o y)) y) nil shared)))
=> t
```

```rbel id=split-tail-identity example
(let xs (list 'a 'b 'c) (bel/id (bel/cadr (bel/split (bel/is 'b) xs)) (bel/cdr xs)))
=> t
```

```rbel id=supplied-explicit-default-skips-effects example
(let events (list nil) (list ((fn (x (o y (do (bel/xar events 'default) x))) y) 'a 'b) (bel/car events)))
=> (b nil)
```
