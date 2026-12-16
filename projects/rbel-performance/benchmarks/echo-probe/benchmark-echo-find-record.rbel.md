# CWR record lookup

Use the exported CWR operation on a synthetic graph with 256 distinct
four-field records plus a newer version of the last reference. A historical
lookup must skip the newer version and return the original list cell.

```rbel code
(namespace nil)
(require "~cwr")
(def fixture/rows (n)
  (let rows nil
    (repeat n
      (push (list (list 'echo-graph 'response n) 1 '(echo) '((state done))) rows)
      (set n (- n 1)))
    rows))
(set fixture/now 2 fixture/before 1
     fixture/rows256 (fixture/rows 256)
     fixture/key (list 'echo-graph 'response 256)
     fixture/missing (list 'echo-graph 'response 0)
     fixture/latest (list fixture/key 2 '(echo) '((state updated)))
     fixture/old (car (reverse fixture/rows256))
     fixture/graph (list nil (list (list 2 (cons fixture/latest fixture/rows256) nil))))
```

```rbel id=echo-record-latest example calls=3
(id (cwr/find--record fixture/graph fixture/key fixture/now) fixture/latest)
=> t
```

```rbel id=echo-record-historical example calls=3
(id (cwr/find--record fixture/graph fixture/key fixture/before) fixture/old)
=> t
```

```rbel id=echo-record-missing example calls=3
(cwr/find--record fixture/graph fixture/missing fixture/now)
=> nil
```
