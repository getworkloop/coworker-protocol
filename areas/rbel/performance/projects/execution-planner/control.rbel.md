# Native planner positive control

```rbel code
(namespace nil)
(set rights '((red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (red a (read)) (blue a (read))))
(def select-right (who keys op)
  (some (fn ((key owner ops)) (and (id owner who) (mem key keys) (mem op ops))) rights))
```

```rbel id=long-search example calls=100
(select-right 'a '(blue blue blue blue blue blue blue blue blue blue blue blue blue blue blue blue blue blue blue blue blue blue blue blue blue blue blue blue blue blue blue blue ) 'read)
=> ((blue a (read)))
```
