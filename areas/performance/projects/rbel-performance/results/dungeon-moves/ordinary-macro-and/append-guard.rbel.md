```rbel id=runtime-append-eight example timing=closure calls=1000
((rbel-closure (items tail) (append items tail))
 (quote (a b c d e f g h)) (quote last))
=> (a b c d e f g h . last)
```
```rbel id=runtime-append-eight-long example timing=closure calls=50000
((rbel-closure (items tail) (append items tail))
 (quote (a b c d e f g h)) (quote last))
=> (a b c d e f g h . last)
```
