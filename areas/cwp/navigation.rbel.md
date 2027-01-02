# Local navigation history

A navigation entry owns a route identifier and a bounded set of local
component booleans. The host supplies current authorized data separately
when activating a page. Never put projections, renderables or subscription
handles in the history. The [Projects walkthrough](memos/task-components.rbel.md#navigate-back-and-forward)
uses route symbols for a local Back and Forward simulation.

## Allocate fresh entries

Use a monotonically increasing id within this history, even when visiting
the same route or replacing a discarded forward path. The entry limit
includes the current page. The instance limit applies to each entry.

```rbel code
(namespace navigation)

(define-function fresh (id route)
  (unless (and route (symbol? route)) (error 'invalid-route))
  (record/create 'id id 'route route 'instances nil))

(define-function start (route limit (optional capacity 128))
  (unless (and (nonnegative-integer? limit) (> limit 0)
               (nonnegative-integer? capacity) (> capacity 0))
    (error 'invalid-history-bound))
  (record/create 'limit limit 'capacity capacity 'next 2
                 'current (fresh 1 route) 'past nil 'future nil))
(export start)

(define-function entry (history) (record/get (record/get history 'current) 'id))
(define-function route (history) (record/get (record/get history 'current) 'route))
(define-function instances (history) (record/get (record/get history 'current) 'instances))
(export entry)
(export route)
(export instances)
```

## Save presentation state

Accept instance fields only for the active entry. A delayed event
cannot toggle a different page with the same route. Refuse an oversized
snapshot so the host can choose which instances to unmount.

```rbel code
(define-function save (history values)
  (unless
    (and (record? values) (<= (length values) (record/get history 'capacity))
         (all? values
           (function ((key fields))
             (and (pair? key) (pair? (first key)) (= (first (first key)) (entry history))
                  (record? fields)
                  (all? fields (function ((name value))
                                 (and (symbol? name) (contains? '(nil t) value))))))))
    (error 'invalid-presentation-state))
  (record/with history 'current
    (record/with (record/get history 'current) 'instances values)))
(export save)

(define-function dispatch (history event)
  (save history (component/dispatch (instances history) event)))
(export dispatch)
```

## Move between entries

Push drops the forward path. Back and Forward move an existing
entry between stacks. At either end a further step leaves the
current entry unchanged. The host reconciles live demand on a change
of entry before displaying the destination.

```rbel code
(define-function push (history route)
  (with (id (record/get history 'next)
         past (prepend (record/get history 'past) (record/get history 'current)))
    (record/with history 'next (+ id 1) 'current (fresh id route)
                 'past (take past (- (record/get history 'limit) 1)) 'future nil)))
(export push)

(define-function move (history source target)
  (let available (record/get history source)
    (if available
        (record/with history 'current (first available) source (rest available)
          target (prepend (record/get history target) (record/get history 'current)))
        history)))

(define-function back (history) (move history 'past 'future))
(define-function forward (history) (move history 'future 'past))
(export back)
(export forward)
```
