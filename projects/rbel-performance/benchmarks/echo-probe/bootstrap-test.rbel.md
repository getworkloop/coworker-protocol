# Reversal through an ordinary Bel closure

Ten new rows push `oldest` to the end of the list. The function
reverses its argument before reading the first element. Getting
`oldest` back checks that the reversal ran inside the closure.

```rbel code
(namespace nil)
(set bench/input '(oldest))
(repeat 10 (push 'row bench/input))
```

```rbel id=rev-check example calls=50
((fn (rows) (car (reverse rows))) bench/input)
=> oldest
```
