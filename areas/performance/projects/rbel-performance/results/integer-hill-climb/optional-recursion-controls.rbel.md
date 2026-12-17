# Recursion parameter controls

```rbel code
(def walk-fixed (xs result)
  (if xs (walk-fixed (cdr xs) (car xs)) result))
(def walk-optional (xs (o result))
  (if xs (walk-optional (cdr xs) (car xs)) result))
(set walk-data (quote (a b c d e f g h i j k l m n o p)))
```

```rbel id=fixed-recursion example
(walk-fixed walk-data nil)
=> p
```

```rbel id=optional-recursion example
(walk-optional walk-data)
=> p
```
