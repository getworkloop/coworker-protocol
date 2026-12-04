# Controls carried forward from PR #90

```rbel id=vm-captured-rest-three example timing=closure calls=100000
(((rbel-closure (result) (rbel-closure (first . rest) result)) 'answer)
 'answer 'second 'third)
=> answer
```

```rbel id=vm-captured-rest-three-long example timing=closure calls=400000
(((rbel-closure (result) (rbel-closure (first . rest) result)) 'answer)
 'answer 'second 'third)
=> answer
```

```rbel id=vm-uncaptured-rest-three example timing=closure calls=100000
((rbel-closure (result . rest) result) 'answer 'second 'third)
=> answer
```

```rbel id=vm-uncaptured-rest-three-long example timing=closure calls=400000
((rbel-closure (result . rest) result) 'answer 'second 'third)
=> answer
```

```rbel id=bel-map-two-lists example
(map cons '(a b c) '(1 2))
=> ((a . 1) (b . 2))
```

```rbel id=bel-map-two-lists-long example calls=2000
(map cons '(a b c) '(1 2))
=> ((a . 1) (b . 2))
```
