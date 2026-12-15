# Whole-number bounds

Check an inclusive range at its upper boundary and just outside it.

```rbel code
(namespace nil)
(set bound 61 lower 0 outside 62)
```

```rbel id=whole-upper example calls=40
(<= lower bound bound)
=> t
```

```rbel id=whole-outside example calls=40
(<= lower outside bound)
=> nil
```
