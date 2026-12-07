# Sizing a random draw

The base-two logarithm rounded up gives the number of independent bits needed to cover the range.

```rbel code
(def ^w (x y|whole)
  (apply * (nof y x)))

(def clog2 (n)
  (if (<= n 2) 1 (inc:clog2 (/ n 2))))

(def randlen (n)
  (read (list (nof n (if (coin) \0 \1)))
        2))

(def rand (n|pint)
  (poll (randlen (clog2 n)) [< _ n]))

(mac wipe args
  `(set ,@(fuse [list _ nil] args)))

```

The example runs with the complete Bel bootstrap loaded.

```rbel example=bootstrap-26
(clog2 8)
=>
3
```
