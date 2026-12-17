# Loaded writer call boundaries

```rbel code
(set bench/write-destination (list 'unset))
(def bench/write-two (destination value)
  (xar destination value))
(def bench/write-one (value)
  (xar bench/write-destination value))
(def bench/write-zero ()
  (xar bench/write-destination 'gm))
```
```rbel id=writer-direct example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (xar bench/write-destination 'gm)))
=> gm
```
```rbel id=writer-zero example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (bench/write-zero)))
=> gm
```
```rbel id=writer-one example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (bench/write-one 'gm)))
=> gm
```
```rbel id=writer-two example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (bench/write-two bench/write-destination 'gm)))
=> gm
```
```rbel id=writer-two-sequence example calls=100
(dyn lock t (dyn err (fn (message) 'caught)
  (let first (bench/write-two bench/write-destination 'gm)
    (let observed (car bench/write-destination)
      (let second (bench/write-two bench/write-destination 'ready)
        (list observed (car bench/write-destination)))))))
=> (gm ready)
```
