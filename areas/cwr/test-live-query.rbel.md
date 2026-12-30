# Live query lifecycle

Run `coworkers/bin/rbel test --dir areas/cwr live-label`. The receiver
creates a missing label during the initial delivery. The subscription
must already be active at that point.

```rbel example=live-label
(do
  (require "live-query.rbel.md")
  (set graph (cwr/initialize--graph
               '((ref local) (runtime_ref here) (bindings ((lee app) (sam app)))
                 (grants ((edit lee (write-entities)) (inspect sam (read-resource)))))
               '((types ((label ((pin (label 20270101)) (fields ((title text)))))))
                 (relationships nil)))
       lee (cwr/open--session graph 'lee) sam (cwr/open--session graph 'sam)
       query '(entity-query (id integer) ((label 20270101) (title text)))
       events nil)
  (define-function change (key title readers)
    (cwr/write--entities lee (list (list (list 'local 'label key)
                                  (record/create 'title title) readers)) '(edit)))
  (define-function receive (status checkpoint value)
    (bel/push (list status checkpoint value) events)
    (when (= checkpoint 0) (change 1 "Ready" '(lee sam))))
  (set cancel (cwr/subscribe--entity-query sam '(inspect) query '((id 1)) receive))
  (reverse events))
=> ((ok 0 nil) (ok 1 ((title "Ready"))))

(do
  (change 2 "Other" '(lee sam))
  (change 1 "Ready" '(lee sam))
  (change 1 "Private" '(lee))
  (change 1 "Shared" '(lee sam))
  (reverse events))
=> ((ok 0 nil) (ok 1 ((title "Ready"))) (ok 4 nil) (ok 5 ((title "Shared"))))

(do
  (bel/xdr (second graph) (list (function args (error 'failed-append))))
  (set failed (try reason (change 1 "Lost" '(lee sam)) reason 'unexpected))
  (bel/xdr (second graph) nil)
  (list failed (length events) (first (cwr/get--graph-state graph))))
=> (failed-append 4 5)

(do
  (bel/xar graph (record/with (first graph) 'grants '((edit lee (write-entities)))))
  (change 2 "Other" '(lee sam))
  (change 1 "Revoked" '(lee sam))
  (cancel)
  (list (length events) (first events)))
=> (5 (unavailable 6 nil))
```
