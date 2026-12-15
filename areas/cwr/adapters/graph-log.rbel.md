# Reopen a CWR graph

Run a trusted pack with the [RBel log host](../../../projects/rbel-log/README.md).
Create a fresh graph from the same pack and setup on each start, then call
`(graph-log/open graph "log" "launch-v1")` before opening sessions. Use one
dedicated local file per graph. The operator supplies a stable revision string
and changes it when the pack, grants or initial resources change. A mismatch
requires an explicit migration or a fresh file.

## Commit a change

A graph checkpoint can have an additional commit containing just a retry
receipt. Keep the log position separate from the checkpoint. Each write
carries the changed resource versions and only the newly prepended requests.
A competing writer invalidates our view. Reopen before retrying.

```rbel code=writer
(namespace graph-log)
(def store (cap position entry)
  (let next (log/append cap position entry)
    (if (id next 'stale) (err 'stale-graph) next)))

(def writer (cap position)
  (fn (checkpoint rows requests previous)
    (let added nil
      (while (no (id requests previous))
        (unless requests (err 'missing-request-history))
        (push (pop requests) added))
      (set position (store cap position
                      (list 'commit checkpoint rows (rev added)))))))
```

## Recover without executing work

The first entry binds the log to a graph and revision. Read the remaining
entries in order, restoring data directly. Install the writer only after
recovery so reading old results never calls an executor or appends records.

```rbel code=open
(def restore (state entry)
  (let (tag version rows requests) entry
    (unless (and (id tag 'commit) (= 4 (len entry))
                 (or (= version (+ 1 (car state)))
                     (and (= version (car state)) (no rows) requests)))
      (err 'invalid-graph-commit))
    (list version (append rows (cadr state)) (append requests (caddr state)))))

(def open (graph cap revision)
  (withs (cell (cadr graph) state (car cell)
          ref (record/get (car graph) 'ref))
    (unless (and ref revision (string revision) (= 0 (car state)) (no (cdr cell)))
      (err 'expected-fresh-graph))
    (withs (header (list 'cwr-log-v1 ref revision)
            first (log/read cap 0)
            position (if first
                         (if (= (cadr first) header) (car first) (err 'wrong-graph-log))
                         (store cap 0 header))
            row nil)
      (while (set row (log/read cap position))
        (unless (= (car row) (+ 1 position)) (err 'missing-graph-entry))
        (set state (restore state (cadr row)) position (car row)))
      (xar cell state)
      (xdr cell (list (writer cap position)))
      graph)))
(export open)
```

See the [restart example](../../../projects/teamworkloop/recovery.rbel.md)
for a complete exchange. Finish extending the pack before attaching the log.
Only store values supported by the [record codec](../../../projects/rbel-log/log.rbel.md).
The file includes private records, so keep it with the trusted host and give
participants access through CWR sessions.

Recovery restores recorded state. It cannot establish whether a pending
external action took effect before a crash. Reconcile that action with its
executor before retrying. Replay currently reads the full history, including
each revision of the conversation's message list.
