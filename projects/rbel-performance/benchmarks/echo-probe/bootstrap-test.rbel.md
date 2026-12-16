# Reversal through an ordinary Bel closure

```rbel code
(namespace nil)
(set bench/input '(oldest))
(repeat 10 (push 'row bench/input))
```

```rbel id=rev-check example calls=50
((fn (rows) (car (reverse rows))) bench/input)
=> oldest
```
