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
(define-function store (cap position entry)
  (let next (log/append cap position entry)
    (if (identical? next 'stale) (error 'stale-graph) next)))

(define-function change (checkpoint rows requests previous)
    (let added nil
      (while (not (identical? requests previous))
        (unless requests (error 'missing-request-history))
        (bel/push (bel/pop requests) added))
      (list 'commit checkpoint rows (reverse added))))

(define-function writer (cap position)
  (function (checkpoint rows requests previous)
    (set position (store cap position (change checkpoint rows requests previous)))))
```

## Recover without executing work

The first entry binds the log to a graph and revision. Read the remaining
entries in order, restoring data directly. Install the writer only after
recovery so reading old results never calls an executor or appends records.

```rbel code=open
(define-function restore-one (state entry)
  (let (tag version rows requests) entry
    (unless (and (identical? tag 'commit) (= 4 (length entry))
                 (all? rows (function (row) (= version (second row))))
                 (or (= version (+ 1 (first state)))
                     (and (= version (first state)) (not rows) requests)))
      (error 'invalid-graph-commit))
    (list version (append rows (second state)) (append requests (third state)))))

(define-function restore (state entry)
  (if (identical? (first entry) 'batch)
      (do (unless (rest entry) (error 'empty-graph-batch))
          ; Avoid capturing the accumulated graph in a traversal callback.
          (let changes (rest entry)
            (while changes
              (set state (restore-one state (first changes)) changes (rest changes))))
          state)
      (restore-one state entry)))

(define-function catch-up (cell cap position (optional block nil))
  (bel/with (state (first cell) row (if block (log/follow cap position) (log/read cap position)))
    (while row
      (unless (= (first row) (+ 1 position)) (error 'missing-graph-entry))
      (set state (restore state (second row)) position (first row) row (log/read cap position)))
    (bel/xar cell state)
    position))

; Replay only the unread suffix. Keep its rows separate until both the
; registrations and the log sequence validate. Old sessions keep the same
; graph and state cell, including the writer installed by attach.
(define-function refresh (graph cap position (optional block nil))
  (with (cell (second graph)
         before (first cell)
         delta (list (list (first before) nil nil))
         next (catch-up delta cap position block))
    (unless (= next position)
      (with (changes (first delta)
             view (cwr/restore--coworkers (list (first graph) delta))
             state (list (first changes)
                         (append (second changes) (second before))
                         (append (third changes) (third before)))
             indexed (cwr/index--changes (record/get (first graph) 'ref) before state (record/get (first view) 'bindings)))
        (bel/xar graph (first view))
        (bel/xar cell indexed)))
    next))

; Cache only log-derived values. Restore setup records from the fresh pack.
(define-function restore-prefix (cell cap start header cache)
  (with (saved (when (identical? cache 'read)
                 (rbel/capability "graph-cache" (list header)))
          cursor (if saved (rbel/integer/from-text (first saved)) start)
          delta (list (if saved (second saved) (list 0 nil nil)))
          position (catch-up delta cap cursor)
          state (first delta))
    ; Authentication alone does not establish that the state decoded.
    (when (identical? cache 'read)
      (rbel/write-text (append (if saved "snapshot restored" "snapshot replay") (list \lf)) rbel/stderr))
    (when (identical? cache 'build)
      (rbel/capability "graph-cache" (list header (rbel/integer/to-text position) state)))
    ; The delta spine is private to this open. Link its tail once, without
    ; copying all recovered rows or traversing any row payload.
    (with (rows (second state) last rows initial (second (first cell)))
      (when rows
        (while (rest last) (set last (rest last)))
        (bel/xdr last initial))
      (bel/xar cell (list (first state) (or rows initial) (third state))))
    position))

(define-function attach (graph cap revision mode (optional prepare) (optional cache))
  (bel/with (cell (second graph) ref (record/get (first graph) 'ref))
    (unless (and ref revision (string? revision) (= 0 (first (first cell))) (not (rest cell)))
      (error 'expected-fresh-graph))
    (with (schema (cwr/compiled--schema (cwr/entity-plan (first cell)))
            header (if schema (list 'cwr-log-v1 ref revision schema)
                       (list 'cwr-log-v1 ref revision))
            header-row (log/read cap 0)
            start (if header-row
                      (if (and (= (first header-row) 1) (= (second header-row) header))
                          1 (error 'wrong-graph-log))
                      (identical? mode 'shared)
                      (if (identical? 'stale (log/append cap 0 header))
                          (if (= (log/read cap 0) (list 1 header)) 1 (error 'wrong-graph-log))
                          1)
                      mode (store cap 0 header)
                      (error 'missing-graph-log))
            initial (first cell)
            pending (list initial)
            position (if (and cache header-row (identical? mode 'shared))
                       (restore-prefix pending cap start header cache)
                       (catch-up pending cap start))
            indexed (cwr/index--changes ref initial (first pending) (record/get (first graph) 'bindings))
            restored (cwr/restore--coworkers (list (first graph) (list indexed))))
      (bel/xar graph (first restored))
      (bel/xar cell indexed)
      (if (identical? mode 'shared)
          (do (bel/xdr cell (list (function args (error 'read-only-graph)))) position)
          (identical? mode 'atomic)
          (let write (function (entry) (when prepare (prepare entry)) (set position (store cap position entry)))
            (bel/xdr cell (list (function (version rows requests previous)
              (write (change version rows requests previous)))))
            (function (draft edit)
              (bel/xar draft (first graph))
              (let (value entry) (graph-log/stage draft (first cell) edit)
                (when entry (write entry))
                (bel/xar graph (first draft))
                (bel/xar cell (first (second draft)))
                value)))
          mode
          (do (bel/xdr cell (list (writer cap position))) graph)
          (do (bel/xdr cell (list (function args (error 'read-only-graph))))
              (function () (set position (refresh graph cap position))))))))

(define-function open (graph cap revision)
  (attach graph cap revision t))
(export open)
```

## Follow commits in a read-only graph

Call `(graph-log/reader graph "log" "launch-v1")` on a fresh graph with an
existing log. It restores the graph once and returns a function. Call that
function before reading to apply subsequent commits and get the new log
position. Existing sessions see the updated state. A gap or invalid commit
leaves the previous state and position intact. Only the log position is
shared. Each consumer tracks its own progress through the conversation.

```rbel code=reader
(define-function reader (graph cap revision) (attach graph cap revision nil))
(export reader)
```

See the [restart example](../../../projects/teamworkloop/recovery.rbel.md)
for a complete exchange. Finish extending the pack before attaching the log.
Only store values supported by the [record codec](../../../projects/rbel-log/log.rbel.md).
The file includes private records, so keep it with the trusted host and give
participants access through CWR sessions.

Recovery restores recorded state. It cannot establish whether a pending
external action took effect before a crash. Reconcile that action with its
executor before retrying. Replay reads the full history. New posts carry one link. Older logs
can contain a complete message list for every revision.

## Share a graph between writers

Open a fresh graph and a private working copy with the same configuration.
Readers see only committed state. Run a change on the working copy and
append all its checkpoints in one log record. If another process wins,
refresh and run the change again. Keep external effects outside the change.
A failed attempt leaves the public graph untouched.

When a member creates a coworker, the writer publishes the new roster
after the append succeeds. Other clients see the registration on their
next refresh or wait. Reopening the graph restores registrations before
the host opens sessions. Existing conversations keep their participants.
See the [two-client test](../../../projects/runtime-coworkers/test_shared.py).

```rbel code=shared

(define-function stage (draft state edit)
  (let changes nil
    (bel/xar (second draft) state)
    (bel/xdr (second draft) (list (function (version rows requests previous)
      (bel/push (change version rows requests previous) changes))))
    (let result (edit)
      (list result (if (rest changes) (prepend (reverse changes) 'batch) (first changes))))))

(export stage)
; One local writer. Stage pure edits as a batch and execute providers on
; the live graph only after the append succeeds.
(define-function atomic (graph cap revision (optional prepare)) (attach graph cap revision 'atomic prepare))
(export atomic)
(define-function shared (graph draft cap revision (optional cache))
  (with (cell (second graph)
          position (attach graph cap revision 'shared nil cache)
          sync (function () (set position (refresh graph cap position)))
          wait (function () (set position (refresh graph cap position t))))
    (bel/xar draft (first graph))
    (list sync wait
      (function (edit)
        (bel/with (next 'stale result nil)
          (while (identical? next 'stale)
            (sync)
            ; Retry from committed bindings, including after a stale append.
            (bel/xar draft (first graph))
            (let (value entry) (stage draft (first cell) edit)
              (set result value next (if entry (log/append cap position entry) position))))
          ; Use the same compact IDs as recovery. Computed exact IDs in
          ; the draft can disable indexed history lookup after a write.
          (unless (= next position)
            (let row (log/read cap position)
              (unless (and row (= (first row) next)) (error 'missing-graph-entry))
              (bel/xar cell (cwr/index--changes (record/get (first graph) 'ref)
                              (first cell) (restore (first cell) (second row))
                              (record/get (first draft) 'bindings)))
              (bel/xar graph (first draft))
              (set position next)))
          result)))))
(export shared)
```
