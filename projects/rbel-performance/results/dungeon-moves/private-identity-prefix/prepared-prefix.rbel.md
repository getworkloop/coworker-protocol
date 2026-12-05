# Prepared private prefix comparisons

The current private callable, prefix, input and comparator are prepared before timing. Real play often compares the two-cell literal marker with an explicit identity comparator. The alternate and default comparator cases exercise the same public results.

```rbel id=begins-identity-match example timing=closure calls=10000
(begins '(lit mac payload) '(lit mac) id)
=> t
```

```rbel id=begins-identity-second-mismatch example timing=closure calls=10000
(begins '(lit clo payload) '(lit mac) id)
=> nil
```

```rbel id=begins-identity-first-mismatch example timing=closure calls=10000
(begins '(other mac payload) '(lit mac) id)
=> nil
```

```rbel id=begins-identity-short example timing=closure calls=10000
(begins '(lit) '(lit mac) id)
=> nil
```

```rbel id=begins-identity-atom example timing=closure calls=10000
(begins 'plain '(lit mac) id)
=> nil
```

```rbel id=begins-custom-comparator example timing=closure calls=10000
(begins '(lit mac payload) '(lit mac) (rbel-closure (a b) (id a b)))
=> t
```

```rbel id=begins-default-comparator example timing=closure calls=10000
(begins '(lit mac payload) '(lit mac))
=> t
```
