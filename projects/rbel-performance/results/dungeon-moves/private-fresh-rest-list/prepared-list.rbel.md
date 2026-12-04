# Prepared private list and fresh-rest controls

Prepare the callable and arguments before timing. The control returns the
fresh spine created by the private rest binder.

```rbel id=private-list-two example timing=closure calls=100000
(list 'first 'second)
=> (first second)
```

```rbel id=private-list-three example timing=closure calls=100000
(list 'first 'second 'third)
=> (first second third)
```

```rbel id=private-bound-rest-two example timing=closure calls=100000
((rbel-closure items items) 'first 'second)
=> (first second)
```

```rbel id=private-bound-rest-three example timing=closure calls=100000
((rbel-closure items items) 'first 'second 'third)
=> (first second third)
```
