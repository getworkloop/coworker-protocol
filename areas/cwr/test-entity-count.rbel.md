# Check the live count operator

Use a tiny record as the backing index. The embedding chooses the
actual lookup structure. Repeated notifications must replace a bit only
once. Unknown replacements and duplicate members decline to the scan.

```rbel example=incremental-count
(do
  (require "~@/areas/cwr/entity-count.rbel.md")
  (set reduce-count (function (prior rows)
                     (cwr/maintain--count prior rows record/get record/with))
       seed (reduce-count nil '((a 1) (b 0)))
       after (reduce-count seed '((a 0) (a 0) (b 0))))
  (list (first seed) (first after) (first (reduce-count after '((b 1))))
        (reduce-count seed '((unknown 1))) (reduce-count nil '((a 1) (a 1)))
        (reduce-count nil nil)))
=> (1 0 1 nil nil (0 nil))

(map '((count (filter items open?)) (sum (filter items open?))
       (count (filter items (= x y))) (count (filter items)))
     cwr/plan--count)
=> (t nil nil nil)
```
