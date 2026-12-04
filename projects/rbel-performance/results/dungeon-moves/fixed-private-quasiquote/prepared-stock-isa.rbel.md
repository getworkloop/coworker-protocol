# Prepared private predicate calls

```rbel id=isa-positive example timing=closure calls=5000
((isa 'mac) '(lit mac))
=> t
```

```rbel id=isa-second-mismatch example timing=closure calls=5000
((isa 'mac) '(lit clo))
=> nil
```

```rbel id=isa-first-mismatch example timing=closure calls=5000
((isa 'mac) '(other mac))
=> nil
```

```rbel id=isa-short example timing=closure calls=5000
((isa 'mac) '(lit))
=> nil
```

```rbel id=isa-atom example timing=closure calls=5000
((isa 'mac) 'plain)
=> nil
```

```rbel id=control-begins-positive example timing=closure calls=5000
(begins '(lit mac) '(lit mac) id)
=> t
```

```rbel id=control-begins-atom example timing=closure calls=5000
(begins 'plain '(lit mac) id)
=> nil
```
