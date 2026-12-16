# Prepared Echo rows

```rbel code=setup
(namespace nil)
(def bench/rows (n)
  (let rows nil
    (repeat n
      (push (list (list 'graph 'response n) 'done) rows)
      (set n (- n 1)))
    rows))
(set bench/short (bench/rows 32)
     bench/long (bench/rows 256))
(def bench/lookup (rows n)
  (let key (list 'graph 'response n)
    (bel/find (fn (row) (= (car row) key)) rows)))
(set bench/zero 0 bench/one 1 bench/small 32 bench/large 256)
(set bench/last-short (car (reverse bench/short))
     bench/last-long (car (reverse bench/long)))
```
