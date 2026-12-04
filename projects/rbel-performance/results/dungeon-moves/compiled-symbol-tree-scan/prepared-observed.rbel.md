# Prepared private pattern scans

Each case calls the existing two-argument closure with the name and tree prepared before timing. The full miss represents the normal fresh-name check. The other cases distinguish the first matching value, a deep match and an atomic input.

```rbel id=pattern-name-missing example timing=closure calls=1000
(host-pattern-contains 'rbel/arguments
  '((record (o field)) (if (car record) (join field (cdr record)) (err 'missing))))
=> nil
```

```rbel id=pattern-name-first example timing=closure calls=1000
(host-pattern-contains 'rbel/arguments
  '(rbel/arguments (if (car record) (join field (cdr record)) (err 'missing))))
=> t
```

```rbel id=pattern-name-last example timing=closure calls=1000
(host-pattern-contains 'rbel/arguments
  '((record (o field)) (if (car record) (join field (cdr record)) (err 'rbel/arguments))))
=> t
```

```rbel id=pattern-name-atom-miss example timing=closure calls=1000
(host-pattern-contains 'rbel/arguments 'different)
=> nil
```

```rbel id=pattern-name-atom-match example timing=closure calls=1000
(host-pattern-contains 'rbel/arguments 'rbel/arguments)
=> t
```

# Private scans at the observed root size

The full miss and the late hit visit 211 values in 105 pairs. The fixture prepares each tree before calling the normal private closure.

```rbel id=pattern-live-size-miss example timing=closure calls=1000
(host-pattern-contains 'rbel/arguments '((((((other-name . (other-name . other-name)) . (other-name . (other-name . other-name))) . ((other-name . (other-name . other-name)) . ((other-name . other-name) . (other-name . other-name)))) . (((other-name . (other-name . other-name)) . (other-name . (other-name . other-name))) . ((other-name . (other-name . other-name)) . ((other-name . other-name) . (other-name . other-name))))) . ((((other-name . (other-name . other-name)) . (other-name . (other-name . other-name))) . ((other-name . (other-name . other-name)) . ((other-name . other-name) . (other-name . other-name)))) . (((other-name . (other-name . other-name)) . ((other-name . other-name) . (other-name . other-name))) . ((other-name . (other-name . other-name)) . ((other-name . other-name) . (other-name . other-name)))))) . (((((other-name . (other-name . other-name)) . (other-name . (other-name . other-name))) . ((other-name . (other-name . other-name)) . ((other-name . other-name) . (other-name . other-name)))) . (((other-name . (other-name . other-name)) . (other-name . (other-name . other-name))) . ((other-name . (other-name . other-name)) . ((other-name . other-name) . (other-name . other-name))))) . ((((other-name . (other-name . other-name)) . (other-name . (other-name . other-name))) . ((other-name . (other-name . other-name)) . ((other-name . other-name) . (other-name . other-name)))) . (((other-name . (other-name . other-name)) . ((other-name . other-name) . (other-name . other-name))) . ((other-name . (other-name . other-name)) . ((other-name . other-name) . (other-name . other-name))))))))
=> nil
```

```rbel id=pattern-live-size-late-match example timing=closure calls=1000
(host-pattern-contains 'rbel/arguments '((((((other-name . (other-name . other-name)) . (other-name . (other-name . other-name))) . ((other-name . (other-name . other-name)) . ((other-name . other-name) . (other-name . other-name)))) . (((other-name . (other-name . other-name)) . (other-name . (other-name . other-name))) . ((other-name . (other-name . other-name)) . ((other-name . other-name) . (other-name . other-name))))) . ((((other-name . (other-name . other-name)) . (other-name . (other-name . other-name))) . ((other-name . (other-name . other-name)) . ((other-name . other-name) . (other-name . other-name)))) . (((other-name . (other-name . other-name)) . ((other-name . other-name) . (other-name . other-name))) . ((other-name . (other-name . other-name)) . ((other-name . other-name) . (other-name . other-name)))))) . (((((other-name . (other-name . other-name)) . (other-name . (other-name . other-name))) . ((other-name . (other-name . other-name)) . ((other-name . other-name) . (other-name . other-name)))) . (((other-name . (other-name . other-name)) . (other-name . (other-name . other-name))) . ((other-name . (other-name . other-name)) . ((other-name . other-name) . (other-name . other-name))))) . ((((other-name . (other-name . other-name)) . (other-name . (other-name . other-name))) . ((other-name . (other-name . other-name)) . ((other-name . other-name) . (other-name . other-name)))) . (((other-name . (other-name . other-name)) . ((other-name . other-name) . (other-name . other-name))) . ((other-name . (other-name . other-name)) . ((other-name . other-name) . (other-name . rbel/arguments))))))))
=> t
```


## Observed 211-value miss

The input recreates the pair topology and leaf values from the most common observed root on the original #90 Dungeon moves. Argument construction runs before the timer.

```rbel id=pattern-observed-211-miss example timing=closure calls=1000
(host-pattern-contains 'rbel/arguments
  (join (join (join (sym "a") (join (sym "achange") nil)) (join (join (sym "d") (join (sym "dchange") nil)) nil)) (join (join (sym "if") (join (join (sym "or") (join (sym "achange") (join (sym "dchange") nil))) (join (join (sym "list") (join (join (sym "if") (join (join (sym "caris") (join (sym "d") (join (join (sym "quote") (join (sym "splice") nil)) nil))) (join (join (sym "if") (join (join (sym "caris") (join (sym "a") (join (join (sym "quote") (join (sym "splice") nil)) nil))) (join (join (sym "quasiquote") (join (join (sym "apply") (join (sym "append") (join (join (sym "spa") (join (join (sym "unquote") (join (join (sym "cadr") (join (sym "a") nil)) nil)) nil)) (join (join (sym "spd") (join (join (sym "unquote") (join (join (sym "cadr") (join (sym "d") nil)) nil)) nil)) nil)))) nil)) (join (join (sym "quasiquote") (join (join (sym "apply") (join (sym "cons") (join (join (sym "unquote") (join (sym "a") nil)) (join (join (sym "spd") (join (join (sym "unquote") (join (join (sym "cadr") (join (sym "d") nil)) nil)) nil)) nil)))) nil)) nil)))) (join (join (sym "caris") (join (sym "a") (join (join (sym "quote") (join (sym "splice") nil)) nil))) (join (join (sym "quasiquote") (join (join (sym "append") (join (join (sym "spa") (join (join (sym "unquote") (join (join (sym "cadr") (join (sym "a") nil)) nil)) nil)) (join (join (sym "unquote") (join (sym "d") nil)) nil))) nil)) (join (join (sym "quasiquote") (join (join (sym "cons") (join (join (sym "unquote") (join (sym "a") nil)) (join (join (sym "unquote") (join (sym "d") nil)) nil))) nil)) nil)))))) (join (sym "t") nil))) (join (join (sym "list") (join (join (sym "list") (join (join (sym "quote") (join (sym "quote") nil)) (join (sym "e") nil))) (join nil nil))) nil)))) nil)))
=> nil
```

```rbel id=vm-captured-rest-three example timing=closure calls=100000
(((rbel-closure (result) (rbel-closure (first . rest) result)) 'answer)
 'answer 'second 'third)
=> answer
```

```rbel id=vm-uncaptured-rest-three example timing=closure calls=100000
((rbel-closure (result . rest) result) 'answer 'second 'third)
=> answer
```

```rbel id=bel-map-two-lists example
(map cons '(a b c) '(1 2))
=> ((a . 1) (b . 2))
```
