# Save channel changes

The [host](cwr.rbel.md) saves the channel directory, message details
and read positions through the same checkpoint routine. When a log
writer is present, it must accept the change before readers see it.
If the write fails, readers still see the previous checkpoint.

```rbel code
(namespace launch-store)
(define-function commit--checkpoint (instance checkpoint records sends)
  (with (cell (second instance)
          before (bel/car cell)
          after (list checkpoint (append records (second before)) sends))
    (when (bel/cdr cell) ((second cell) checkpoint records sends (third before)))
    (bel/xar cell after)))


```

Updating the shared directory keeps its existing readers.

```rbel code
(define-function save--directory (instance ref directory)
  (with (state (cwr/get--graph-state instance)
          row (cwr/find--record instance ref (first state))
          next (+ 1 (first state)))
    (commit--checkpoint instance next
      (list (list ref next (third row)
        (record/with (third (rest row)) 'directory directory))) (third state))))
(export save--directory)

```

A post keeps its timestamp and any attached files with the message.

```rbel code
; Store time in the same graph transaction as the new publication.
(define-function stamp (instance ref time (optional files) (optional work) (optional schedule))
  (when time
    (with (state (cwr/get--graph-state instance)
            row (cwr/find--record instance ref (first state))
            next (+ 1 (first state)))
      (commit--checkpoint instance next
        (list (list ref next (third row)
          (let data (record/with (third (rest row)) 'posted_ms time)
            (if schedule (record/with data 'schedule_ref schedule)
                work (record/with data 'work_updates work)
                files (record/with data 'files files) data)))) (third state)))))
(export stamp)

```

Only the reader who advanced a read position can see that position.

```rbel code
(define-function save--position (instance ref actor through)
  (with (state (cwr/get--graph-state instance)
          next (+ 1 (first state)))
    (commit--checkpoint instance next
      (list (list ref next (list actor) (record/create 'through through))) (third state))))
(export save--position)
```

A schedule belongs to its requester. Only its labeled source and reply
become shared with conversation readers when it runs.

```rbel code
(define-function save--schedule (instance ref data)
  (with (state (cwr/get--graph-state instance) next (+ 1 (first state)))
    (commit--checkpoint instance next
      (list (list ref next (list (first (third ref))) data)) (third state))
    data))
(export save--schedule)
```

The host resolves schedule requests without a provider turn. Mark the
source in the same batch as its confirmation or clarification.

```rbel code
(define-function handled (instance ref)
  (with (state (cwr/get--graph-state instance)
         row (cwr/find--record instance ref (first state))
         next (+ 1 (first state)))
    (commit--checkpoint instance next
      (list (list ref next (third row)
        (record/with (third (rest row)) 'handled_locally t))) (third state))))
(export handled)
```
