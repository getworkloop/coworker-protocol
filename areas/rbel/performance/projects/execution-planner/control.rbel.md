# Native planner positive control

The only matching permission is at the end of the list. Every red
entry has the right owner and operation, but the request names only
blue. The search must return the tail beginning with the blue entry.
Use this example to [check the planner](INTENT.md) before comparing
timings.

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
