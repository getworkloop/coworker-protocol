# Higher-order closure components

```rbel code
(set text-read-probe-combined (cor variable atom))
```

```rbel id=cor-construct-8 example
(do (map (fn (x) (do (cor variable atom) x)) '(a b c d e f g h)) 'done)
=> done
```

```rbel id=cor-control-8 example
(do (map (fn (x) x) '(a b c d e f g h)) 'done)
=> done
```

```rbel id=cor-call-8 example
(do (map (fn (x) (do (text-read-probe-combined x) x)) '(a b c d e f g h)) 'done)
=> done
```

```rbel id=cor-singleton-identity example
(id (cor variable) variable)
=> t
```
