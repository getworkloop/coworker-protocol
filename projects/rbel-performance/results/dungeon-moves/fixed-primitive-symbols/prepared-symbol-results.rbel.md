# Prepared primitive symbol results

The evaluator resolves the primitive and its arguments before timing.

```rbel id=primitive-id-true example timing=closure calls=100000
(id 'same 'same)
=> t
```

```rbel id=primitive-id-false example timing=closure calls=100000
(id 'same 'different)
=> nil
```

```rbel id=primitive-type-pair example timing=closure calls=100000
(type '(one two))
=> pair
```

```rbel id=primitive-type-symbol example timing=closure calls=100000
(type 'one)
=> symbol
```
