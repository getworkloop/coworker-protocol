# Save the shared channel directory in the graph transaction

```rbel code
(namespace launch-store)
(define-function commit--checkpoint (instance checkpoint records sends)
  (with (cell (second instance)
          before (bel/car cell)
          after (list checkpoint (append records (second before)) sends))
    (when (bel/cdr cell) ((second cell) checkpoint records sends (third before)))
    (bel/xar cell after)))


(define-function save--field (instance ref field value)
  (with (state (cwr/get--graph-state instance)
          row (cwr/find--record instance ref (first state))
          next (+ 1 (first state)))
    (commit--checkpoint instance next
      (list (list ref next (third row)
        (record/with (third (rest row)) field value))) (third state))))
(export save--field)
(define-function save--directory (instance ref directory)
  (save--field instance ref 'directory directory))
(export save--directory)

; Store time in the same graph transaction as the new publication.
(define-function stamp (instance ref time)
  (when time
    (with (state (cwr/get--graph-state instance)
            row (cwr/find--record instance ref (first state))
            next (+ 1 (first state)))
      (commit--checkpoint instance next
        (list (list ref next (third row)
          (record/with (third (rest row)) 'posted_ms time))) (third state)))))
(export stamp)

(define-function save--position (instance ref actor through)
  (with (state (cwr/get--graph-state instance)
          next (+ 1 (first state)))
    (commit--checkpoint instance next
      (list (list ref next (list actor) (record/create 'through through))) (third state))))
(export save--position)
```
