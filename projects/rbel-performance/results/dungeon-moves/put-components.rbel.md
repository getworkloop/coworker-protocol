# Eight-row put component profile

The dynamic cases use the benchmark suite’s Dungeon lock and error-handler bindings. Each filter visits the same eight rows. Comparator closures are prepared before measurement.

```rbel code
(set rows '((a . z) (b . z) (c . z) (d . z) (e . z) (f . z) (g . z) (h . z)))
(set cmp (let f = (fn (x y) (f (car x) y))))
(set direct (fn (x y) (= (car x) y)))
```
```rbel id=put-plain example calls=10
(put 'd 'v rows)
=> ((d . v) (a . z) (b . z) (c . z) (e . z) (f . z) (g . z) (h . z))
```

```rbel id=put-dyn example calls=10
(dyn lock t (dyn err (fn (message) 'caught) (put 'd 'v rows)))
=> ((d . v) (a . z) (b . z) (c . z) (e . z) (f . z) (g . z) (h . z))
```

```rbel id=rem-captured example calls=10
(dyn lock t (dyn err (fn (message) 'caught) (rem 'd rows cmp)))
=> ((a . z) (b . z) (c . z) (e . z) (f . z) (g . z) (h . z))
```

```rbel id=rem-direct example calls=10
(dyn lock t (dyn err (fn (message) 'caught) (rem 'd rows direct)))
=> ((a . z) (b . z) (c . z) (e . z) (f . z) (g . z) (h . z))
```

```rbel id=cmp-hit example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (cmp '(d . z) 'd)))
=> t
```

```rbel id=cmp-miss example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (cmp '(a . z) 'd)))
=> nil
```

```rbel id=direct-hit example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (direct '(d . z) 'd)))
=> t
```

```rbel id=bindings-only example calls=100
(dyn lock t (dyn err (fn (message) 'caught) 'ready))
=> ready
```
