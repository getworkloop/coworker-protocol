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

; Only the authenticated reader can read this record. Keep it separate
; from conversations, whose readers change when a member joins.
(define-function save--seen (instance ref actor position)
  (with (state (cwr/get--graph-state instance)
          next (+ 1 (first state)))
    (commit--checkpoint instance next
      (list (list ref next (list actor) (record/create 'through position))) (third state))))
(export save--seen)
(export save--directory)
```
