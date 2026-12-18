# A pending response can become stale between polls

Two pending tasks share the same session. Append each completion to the
same graph. A poll must return the oldest live task and finally nothing.

```rbel example=echo-oldest-live-response
(do (require "~@/areas/performance/projects/rbel-performance/benchmarks/history/echo.rbel.md")
  (withs (first-ref '(echo-graph response first)
          last-ref '(echo-graph response last)
          rows (list (history/row last-ref 2 'pending 'echo)
                     (history/row first-ref 1 'pending 'echo))
          cell (list (list 2 rows nil))
          session (cwr/open--session (list (first history/echo) cell) 'echo 'echo)
          poll (fn () (cwr/next--response session '(echo)))
          oldest (poll))
    (push (history/row first-ref 3 'completed 'echo) rows)
    (xar cell (list 3 rows nil))
    (let next (poll)
      (push (history/row last-ref 4 'completed 'echo) rows)
      (xar cell (list 4 rows nil))
      (list oldest next (poll)))))
=> ((echo-graph response first) (echo-graph response last) nil)
```
