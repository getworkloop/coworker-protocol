# Actual rem predicate called by real keep

```rbel code
(set rows '((a . z) (b . z) (c . z) (d . z) (e . z) (f . z) (g . z) (h . z)))
(set cmp (let f = (fn (x y) (f (car x) y))))
(set direct (fn (x y) (= (car x) y)))
```
```rbel id=rem-captured example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (rem 'd rows cmp)))
=> ((a . z) (b . z) (c . z) (e . z) (f . z) (g . z) (h . z))
```
```rbel id=rem-direct example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (rem 'd rows direct)))
=> ((a . z) (b . z) (c . z) (e . z) (f . z) (g . z) (h . z))
```
