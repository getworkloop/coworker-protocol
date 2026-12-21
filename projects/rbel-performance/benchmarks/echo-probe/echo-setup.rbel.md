# Prepared Echo rows

Prepare two lists before timing the [search](benchmark-echo-search.rbel.md).
The keys run from 1 to 32 or from 1 to 256. Saving each last row lets
the benchmark check whether the search returned the original row.

```rbel code=setup
(namespace nil)
(def bench/rows (n)
  (let rows nil
    (repeat n
      (bel/push (list (list 'graph 'response n) 'done) rows)
      (set n (- n 1)))
    rows))
(set bench/short (bench/rows 32)
     bench/long (bench/rows 256))
(def bench/lookup (rows n)
  (let key (list 'graph 'response n)
    (bel/find (fn (row) (= (bel/car row) key)) rows)))
(set bench/zero 0 bench/one 1 bench/small 32 bench/large 256)
(set bench/last-short (bel/car (reverse bench/short))
     bench/last-long (bel/car (reverse bench/long)))
```
