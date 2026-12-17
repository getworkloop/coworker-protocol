# Save the shared channel directory in the graph transaction

```rbel code
(namespace launch-store)
(define-function commit--checkpoint (instance checkpoint records sends)
  (with (cell (second instance)
          before (bel/car cell)
          after (list checkpoint (append records (second before)) sends))
    (when (bel/cdr cell) ((second cell) checkpoint records sends (third before)))
    (bel/xar cell after)))


(define-function save--directory (instance ref directory)
  (with (state (cwr/get--graph-state instance)
          row (cwr/find--record instance ref (first state))
          next (+ 1 (first state)))
    (commit--checkpoint instance next
      (list (list ref next (third row)
        (record/with (third (rest row)) 'directory directory))) (third state))))
(export save--directory)
```
