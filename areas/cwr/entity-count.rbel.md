# Plan a live filtered count in CWR

i2 describes which data a reader needs. CWR chooses a physical plan
for the checked query. An identity lookup with integer projections
can maintain a separate contribution index for each eligible count.
The subscription supplies the reader, exact predecessor and complete
change set. The evaluator retains a plan only after it can authorize
the whole collection and account for every dependency.

This rule runs independently of the language execution planner.
Set `CWR_DISABLE_INCREMENTAL=1` for the full scan control. Hosts without
environment access can still run the ordinary scan.

```rbel code
(namespace cwr)

(define-function plan--live-counts? (query)
  (and (= (first (second query)) 'id)
       (all? (rest (third query)) (function (field) (= (second field) 'integer)))
       (safe (not (= "1" (rbel/getenv "CWR_DISABLE_INCREMENTAL"))))))
(export plan--live-counts?)

(define-function plan--count (form)
  (and (= (first form) 'count) (= (length form) 2)
       (let filter-form (second form)
         (and (= (length filter-form) 3) (= (first filter-form) 'filter)
              (symbol? (second filter-form)) (symbol? (third filter-form))))))
(export plan--count)

; A replacement set may include repeated notifications. Subtract the
; bit currently in the working index, never the original bit twice.
; Decline duplicate members during initialization (bag semantics).
(define-function maintain--count (previous entries lookup insert)
  (with ((total tree) (or previous (list 0 nil)) valid t)
    (while entries
      (with ((key bit) (bel/pop entries) old (lookup tree key))
        (if (if previous (not old) old) (set valid nil)
            (unless (and old (= (first old) bit))
              (set total (+ (- total (if old (first old) 0)) bit)
                   tree (insert tree key (list bit)))))))
    (when valid (list total tree))))
(export maintain--count)
```
