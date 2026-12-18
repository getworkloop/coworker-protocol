# Refresh a read-only view after recovery

The recovery test appends this block to the disposable replay document.
Reject a malformed suffix without exposing any partially refreshed state.

```rbel code=incremental
(set view (fresh))
(set refresh (graph-log/reader view "log" "demo-v1"))
(define-function snapshot () (cwr/get--graph-state view))
(set initial (snapshot) start (refresh))
(unless (identical? initial (snapshot)) (error 'replayed-history))
(unless (identical? (try problem (create-thread view) problem nil) 'read-only-graph)
  (error 'reader-accepted-write))
(create-thread graph)
(unless (and (identical? initial (snapshot)) (= (refresh) (+ 1 start))
             (= (first (snapshot)) (checkpoint)))
  (error 'wrong-incremental-state))
(set receipt (list 'commit (checkpoint) nil '(retry)))
(set receipt-position (log/append "log" (refresh) receipt))
(unless (and (= receipt-position (refresh)) (identical? 'retry (first (third (snapshot)))))
  (error 'missing-receipt))
; A fresh reader must recover the receipt at the same checkpoint too.
(set stable (snapshot))
(set reopened (fresh))
(set resume-reader (graph-log/reader reopened "log" "demo-v1"))
(set recovered (cwr/get--graph-state reopened))
(unless (and (= (resume-reader) receipt-position) (= (first recovered) (checkpoint))
             (identical? 'retry (first (third recovered))))
  (error 'lost-retry-on-reopen))
(log/append "log" (log/append "log" receipt-position receipt) '(commit 0 nil nil))
(unless (and (identical? (try problem (refresh) problem nil) 'invalid-graph-commit)
             (identical? stable (snapshot)))
  (error 'partial-refresh))
```
