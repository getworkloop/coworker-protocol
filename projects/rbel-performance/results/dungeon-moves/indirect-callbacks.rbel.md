# Captured operators in association-list updates

```rbel code
(set cb-rows '((a . z) (b . z) (c . z) (d . z) (e . z) (f . z) (g . z) (h . z)))
(def cb-direct-keep (key rows)
  (keep (fn (row) (no (= (car row) key))) rows))
(def cb-indirect-keep (key rows compare)
  (keep (fn (row) (no (compare (car row) key))) rows))
```

```rbel id=put example calls=10
(put 'd 'v cb-rows)
=> ((d . v) (a . z) (b . z) (c . z) (e . z) (f . z) (g . z) (h . z))
```

```rbel id=direct example calls=10
(cb-direct-keep 'd cb-rows)
=> ((a . z) (b . z) (c . z) (e . z) (f . z) (g . z) (h . z))
```

```rbel id=indirect example calls=10
(cb-indirect-keep 'd cb-rows =)
=> ((a . z) (b . z) (c . z) (e . z) (f . z) (g . z) (h . z))
```
