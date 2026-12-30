# Live entity queries

Call `(cwr/subscribe--entity-query session grants query bindings receive)`
with a [query value](entity-query.rbel.md) and a trusted local receiver.
The receiver gets `(status checkpoint result)` as three arguments.
Replace the whole view on `ok`, including an empty result. Clear it and
stop on `unavailable`. Call the returned function to cancel. Invalid
initial requests raise the same error as a one-shot query.

This API watches the local checkpoint writer, including a graph opened
with `graph-log/open`. Subscriptions live in memory. Reopen them after
recovery. Staged drafts and external log refreshes use separate state
replacement paths outside this API.

```rbel code
(namespace cwr)
(require "entity-query.rbel.md")
```

## Decide which queries to run

The index records the references it consulted during one projection.
Compare them with the whole commit, including both ends of any selected
link. A configuration or schema change invalidates every selection.
Check the session grant even on an unrelated commit.

```rbel code
(define-function affected? (dependencies records)
  (find records (function (row) (contains? dependencies (first row)))))

(define-function refresh--query (session grants query bindings receive previous records)
  (with ((actor graph) (cwr/authorize--operation session 'read-resource grants)
         state (cwr/get--graph-state graph) plan (cwr/entity-plan state)
         config (first graph)
         (old-config old-plan dependencies result) (or (first previous) (list nil nil nil nil)))
    (when (or (not (identical? config old-config))
              (not (identical? plan old-plan))
              (affected? dependencies records))
      (with (reads (list nil)
             value (cwr/execute--entity-query session grants query bindings reads)
             changed (or (not (first previous)) (not (= value result))))
        (bel/xar previous (list config plan (first reads) value))
        (when changed (receive 'ok (first state) value))))))
```

## Subscribe on the writer

Registration, the initial read and each commit run on the same RBel
writer. Register before reading and install the new dependencies before
calling the receiver. No pending result can outlive cancellation. Keep
receivers short and schedule subsequent writes outside commit delivery.

```rbel code
(define-function forget--query (listeners slot)
  (when (first slot)
    (bel/xar slot nil)
    (bel/xar listeners
      (filter (first listeners) (function (item) (not (identical? item slot)))))))

(define-function query-listener (session grants query bindings receive previous cell)
  (function (listeners slot records)
    (try reason
      (refresh--query session grants query bindings receive previous records)
      (do (forget--query listeners slot)
          (receive 'unavailable (first (first cell)) nil))
      nil)))

(define-function subscribe--entity-query (session grants query bindings receive)
  (let (actor graph) (cwr/authorize--operation session 'read-resource grants)
    (unless (third graph) (bel/xdr (rest graph) (list (list nil nil))))
    (with (listeners (third graph) previous (list nil)
           slot (list (query-listener session grants query bindings receive previous (second graph)))
           cancel (function () (forget--query listeners slot)))
      (bel/xar listeners (prepend (first listeners) slot))
      (try reason
        (refresh--query session grants query bindings receive previous nil)
        (do (cancel) (error reason))
        cancel))))
(export subscribe--entity-query)
```
