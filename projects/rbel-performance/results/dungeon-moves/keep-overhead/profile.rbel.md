```rbel code
(set bench-put-comparator (let f = (fn (x y) (f (car x) y)))
     bench-keep-row '((a . z)))
(set bench-rem-predicate (let f bench-put-comparator (let x 'd [no (f _ x)])))
```

```rbel id=keep-rem-predicate example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (keep bench-rem-predicate bench-keep-row)))
=> ((a . z))
```
```rbel id=keep-trivial-predicate example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (keep (fn (row) t) bench-keep-row)))
=> ((a . z))
```
```rbel id=standalone-rem-predicate example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (bench-rem-predicate '(a . z))))
=> t
```
```rbel id=keep-empty example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (keep bench-rem-predicate nil)))
=> nil
```
```rbel id=keep-reject-row example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (keep bench-rem-predicate '((d . z)))))
=> nil
```
