# Live query lifecycle

Run `coworkers/bin/rbel test --dir areas/cwr live-label live-cancel`. The receiver
creates a missing label during the initial delivery. The subscription
must already be active at that point.

```rbel example=live-label
(do
  (require "live-query.rbel.md")
  (set graph (cwr/initialize--graph
               '((ref local) (runtime_ref here) (bindings ((lee app) (sam app)))
                 (grants ((edit lee (write-entities)) (inspect sam (read-resource)))))
               '((types ((label ((publisher local)
                                 (pin ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913)
                                       (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913@01a2c7e6-dd36-7683-8cbe-73fd9a675cc0))) (fields ((title text)))))))
                 (relationships nil)))
       lee (cwr/open--session graph 'lee) sam (cwr/open--session graph 'sam)
       query '(entity-query (id integer) (cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913@01a2c7e6-dd36-7683-8cbe-73fd9a675cc0 (title text)))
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

## Cancel during delivery

The newer receiver can cancel the older one before its turn. A failed
receiver must also leave the writer usable. The replacement for the
next commit reaches the remaining receiver exactly once.

```rbel example=live-cancel
(do
  (require "live-query.rbel.md")
  (set graph (cwr/initialize--graph
               '((ref local) (runtime_ref here) (bindings ((lee app)))
                 (grants ((access lee (write-entities read-resource)))))
               '((types ((label ((publisher local)
                                 (pin ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913)
                                       (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913@01a2c7e6-dd36-7683-8cbe-73fd9a675cc0))) (fields ((title text)))))))
                 (relationships nil)))
       lee (cwr/open--session graph 'lee) visits nil)
  (define-function watch (receive)
    (cwr/subscribe--entity-query lee '(access)
      '(entity-query (id integer) (cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913@01a2c7e6-dd36-7683-8cbe-73fd9a675cc0 (title text))) '((id 1)) receive))
  (define-function replace--title (title)
    (cwr/write--entities lee
      (list (list '(local label 1) (record/create 'title title) '(lee))) '(access)))
  (set stop (watch (function (status checkpoint value) (bel/push 'older visits)))
       keep (watch (function (status checkpoint value)
                     (when (> checkpoint 0) (stop))
                     (bel/push checkpoint visits)))
       broken (watch (function (status checkpoint value)
                       (when (> checkpoint 0) (error 'closed)))))
  (list (replace--title "One") (replace--title "Two") (reverse visits)))
=> (1 2 (older 0 1 2))

(do
  (keep)
  (broken)
  (replace--title "Three")
  (reverse visits))
=> (older 0 1 2)
```

## Missing predecessor and patch bases

Simulate a writer replacement outside the delivery path. The next
unrelated commit must invalidate the old projection and deliver a full
snapshot. A later patch names the last *delivered* checkpoint.

```rbel example=live-row-gap
(do
  (require "live-query.rbel.md")
  (set graph (cwr/initialize--graph
               '((ref local) (runtime_ref here) (bindings ((lee app)))
                 (grants ((access lee (write-entities read-resource)))))
               '((types ((label ((publisher local)
                                 (pin ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913)
                                       (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913@01a2c7e6-dd36-7683-8cbe-73fd9a675cc0))) (fields ((title text)))))))
                 (relationships nil)))
       lee (cwr/open--session graph 'lee) log nil current nil)
  (define-function write-label (id text)
    (cwr/write--entities lee
      (list (list (list 'local 'label id) (record/create 'title text) '(lee))) '(access)))
  (write-label 1 "First")
  (set stop (cwr/subscribe--entity-query lee '(access)
        '(entity-query (id integer) (cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913@01a2c7e6-dd36-7683-8cbe-73fd9a675cc0 (title text)))
        '((id 1))
        (function (status at value)
          (set current (cwr/apply--query-event current status at value))
          (bel/push (list status at value) log)) t)
       listeners (third graph) saved (first listeners))
  (bel/xar listeners nil)
  (write-label 1 "Skipped")
  (bel/xar listeners saved)
  (write-label 2 "Other")
  (write-label 2 "Other again")
  (write-label 1 "Final")
  (stop)
  (list current (reverse log)))
=> ((5 ((title "Final"))) ((ok 1 ((title "First"))) (ok 3 ((title "Skipped"))) (patch 5 (3 ((title nil "Final"))))))

; A replacement removes a hidden field while preserving an authorized nil.
(cwr/apply--query-event '(1 ((rows (((name "A") (private "X"))))))
  'patch 2 '(1 ((rows 0 ((name "A") (owner nil))))))
=> (2 ((rows (((name "A") (owner nil))))))
```
