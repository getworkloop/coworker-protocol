# Symbol membership

Exercise short reader and grant lists with a two-argument search.
Check the identity of each returned suffix and keep unrelated cases
on the ordinary path.

```rbel code
(namespace nil)
(set readers '(console echo mirror) grants '(echo) operations '(post read-resource execute--invocation))
(def allowed (actor operation)
  (and (mem actor readers) (mem actor grants) (mem operation operations)))
```

```rbel id=symbol-reader example calls=40
(id (mem 'echo readers) (cdr readers))
=> t
```

```rbel id=symbol-miss example calls=40
(mem 'guest readers)
=> nil
```

```rbel id=symbol-allowed example calls=40
(id (allowed 'echo 'read-resource) (cdr operations))
=> t
```

```rbel id=supplied-predicate example calls=40
(id (mem 'echo readers id) (cdr readers))
=> t
```

```rbel id=non-symbol example calls=40
(mem "key" (list "none" "key" "tail"))
=> ("key" "tail")
```
