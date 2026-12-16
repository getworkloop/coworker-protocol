# Restart the same graph in fresh processes

Only the temporary log receives the synthetic invalid suffix. Check the
actual stored entries around replay and the rejected revision.

```rbel code
(namespace nil)
(require "~@/projects/teamworkloop/fixtures.rbel.md")
(set database (append root "/graph.sqlite") doc (append project "/recovery.rbel.md"))
(define-function run-doc (file) (io "run" (arr binary database file) (append project "/../..")))
(define-function verify-run (file expected)
  (let (_ status output errors) (run-doc file)
    (unless (= status 0) (error errors))
    (assert-equal output expected)))
(define-function entries () (io "sql" database "SELECT position, entry FROM log ORDER BY position"))
(verify-run doc "model 2")
(verify-run doc "model 4")
(set history (entries))
(unless (> (length (rest history)) 1) (error 'missing-entries))
(verify-run doc "4")
(assert-equal (entries) history)
(set wrong (append root "/wrong.rbel.md"))
(io "create" wrong (io "replace" (io "file" doc) "demo-v1" "demo-v2"))
(let (_ status output errors) (run-doc wrong)
  (when (or (= status 0) (= errors (io "replace" errors "wrong-graph-log" "")))
    (error 'revision-not-rejected)))
(assert-equal (entries) history)
(set incremental (append root "/incremental.rbel.md"))
(io "create" incremental (cat (io "file" doc) (list \lf) (io "file" (append project "/incremental.rbel.md"))))
(verify-run incremental "4")
(say "Passed recovery, retries, stale writes, revision and incremental reader checks")
```
