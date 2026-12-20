# Select a row by owner and allowed operations

The red row belongs to `a` but allows only editing. The blue row
also permits reading. A successful search returns the list starting
at blue. Asking for green fails because green belongs to `b`.

```rbel code
(namespace nil)
(set rights '((red a (edit)) (blue a (read edit)) (green b (read))))
(def select-right (who keys op)
  (some (fn ((key owner ops)) (and (id owner who) (mem key keys) (mem op ops))) rights))
```

```rbel id=conjunction-hit example calls=20
(id (select-right 'a '(red blue) 'read) (cdr rights))
=> t
```

```rbel id=conjunction-miss example calls=20
(select-right 'a '(green) 'read)
=> nil
```
