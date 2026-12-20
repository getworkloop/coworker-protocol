# Lookup in a live synthetic session

The graph binds three sessions. Look up each binding in reverse
order of opening. A lookup must return the requested session’s own
name, even after two more sessions have opened.

```rbel code
(namespace nil)
(require "~cwr")
(set id-fixture/graph (list '((runtime_ref fixture) (bindings ((a a) (b b) (c c))))))
(set id-fixture/a (cwr/open--session id-fixture/graph 'a)
     id-fixture/b (cwr/open--session id-fixture/graph 'b)
     id-fixture/c (cwr/open--session id-fixture/graph 'c))
```

```rbel id=identity-binding-first example calls=20
(car (cwr/get--session-binding id-fixture/c))
=> c
```

```rbel id=identity-binding-middle example calls=20
(car (cwr/get--session-binding id-fixture/b))
=> b
```

```rbel id=identity-binding-last example calls=20
(car (cwr/get--session-binding id-fixture/a))
=> a
```
