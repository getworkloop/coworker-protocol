# A rule change needs the old quorum

```rbel code
(require "~@/projects/policy-review/policy.rbel.md")
(define-function ref-at (kind n) (list 'office kind n))
(define-function value (rows ref) (third (rest (get ref rows))))
(define-function check (expected actual)
  (unless (= expected actual)
    (do (rbel/write-text (to-text (list 'expected expected 'got actual)) rbel/stderr)
        (error 'failed))))
(set graph (review/fresh) draft (review/fresh) client (graph-log/shared graph draft "log" review/revision))
(define-function tip () (first (cwr/get--graph-state graph)))
(define-function run (actor id command)
  ((third client) (function () (review/submit (cwr/open--session draft actor) id command))))
(define-function expect-error (reason actor id command)
  (let before (tip)
    (check reason (try problem (run actor id command) problem 'unexpected-success))
    (check before (tip))))
(define-function vote (actor proposal)
  (run actor (list 'vote proposal) (list 'approve proposal)))
(define-function publish (proposal)
  (run 'pat (list 'publish proposal) (list 'publish proposal)))
; Stage all publication rows, then let a second writer win the SQLite
; append. Only the test harness interleaves a write inside the callback.
(define-function race (proposal revoke reason)
  (with (before (tip) rival (graph-log/open (review/fresh) "log" review/revision)
         admin (cwr/open--session rival 'admin) staged nil)
    (check reason
      (try result
        ((third client) (function ()
          (let at (review/submit (cwr/open--session draft 'pat) 'race (list 'publish proposal))
            (when staged (error 'unexpected-retry-success))
            (set staged t)
            (review/submit admin revoke revoke)
            at)))
        result 'unexpected-success))
    (check t staged)
    (check (+ before 1) (tip))
    (check nil (cwr/find--record graph (ref-at 'decision (tip)) (tip)))
    (check nil (record/get (value (second (cwr/get--graph-state graph))
                           (ref-at 'proposal proposal)) 'published))))
(define-function threshold ()
  (record/get (cwr/read--resource (cwr/open--session graph 'reader) review/policy) 'minimum))
```

## Can the next quorum still meet?

On a separate in-memory graph, all five voters approve six. Even with
five fresh approvals, Pat can no longer lower the minimum to four.

```rbel code
(when (= 0 (tip))
  (let office (review/fresh)
    (let act (function (actor id command)
               (review/submit (cwr/open--session office actor) id command))
      (act 'admin 'init '(bootstrap))
      (let raise (act 'author 'raise '(propose 1 6))
        (each actor '(a b c d e) (act actor 'yes (list 'approve raise)))
        (check 8 (act 'pat 'install (list 'publish raise))))
      (let lower (act 'author 'lower '(propose 8 4))
        (each actor '(a b c d e) (act actor 'again (list 'approve lower)))
        (check 'quorum
          (try problem (act 'pat 'undo (list 'publish lower)) problem 'unexpected-success))
        (check 14 (first (cwr/get--graph-state office)))
        (check 6 (record/get (cwr/read--resource (cwr/open--session office 'reader) review/policy)
                             'minimum))))))
```

## Publish and reopen the SQLite graph

```rbel code
(if (= 0 (tip))
 (do
  (run 'admin 'init '(bootstrap))
  (expect-error 'permission-denied 'guest 'open '(propose 1 3))
  (expect-error 'invalid-command 'author 'bad '(propose 1 0))
  (set p (run 'author 'open '(propose 1 3))
       other (run 'author 'different '(propose 1 2)))
  (expect-error 'permission-denied 'guest 'vote (list 'approve p))
  (each actor '(a b c) (vote actor p))
  (let before (tip)
    (vote 'a p)
    (check before (tip)))
  (expect-error 'id-reuse 'a (list 'vote p) (list 'approve other))
  (run 'a 'repeat (list 'approve p))
  (expect-error 'quorum 'pat 'early (list 'publish p))
  (vote 'd p)
  (expect-error 'quorum 'pat 'four (list 'publish p))
  (vote 'e p)
  (expect-error 'quorum 'pat 'wrong (list 'publish other))
  (expect-error 'permission-denied 'a 'wrong (list 'publish p))
  (check 5 (threshold))
  ; A substituted edit in a test copy cannot inherit the five approvals.
  (with (rows (second (cwr/get--graph-state graph)) ref (ref-at 'proposal p)
         altered (record/with (value rows ref) 'minimum 2)
         copy (review/fresh))
    (bel/xar (second copy) (list 9 (prepend rows (list ref 9 '(pat) altered)) nil))
    (check 'invalid-evidence
      (try result (review/submit (cwr/open--session copy 'pat) 'substitute (list 'publish p)) result 'unexpected-success)))
  (check 'aborted
    (try result ((third client) (function ()
      (review/submit (cwr/open--session draft 'pat) 'abort (list 'publish p))
      (error 'aborted))) result 'unexpected-success))
  (check 9 (tip))
  (check 5 (threshold))
  ; A competitor publishes the exact edit first under another ID.
  ; The staged writer must see the closure on retry.
  (with (rival (review/fresh) writer (third (graph-log/shared (review/fresh) rival "log" review/revision)))
    (check 'closed
      (try result ((third client) (function ()
        (review/submit (cwr/open--session draft 'pat) 'lost (list 'publish p))
        (writer (function ()
          (review/submit (cwr/open--session rival 'pat) (list 'publish p) (list 'publish p))))))
        result 'unexpected-success)))
  (set k (publish p))
  (check 10 k)
  (check 3 (threshold))
  (check k (publish p))
  (expect-error 'closed 'a 'late (list 'approve p))
  (expect-error 'closed 'pat 'again (list 'publish p))
  (expect-error 'stale 'pat 'old (list 'publish other))
  (expect-error 'stale 'author 'old '(propose 1 4))
  (set q (run 'author 'next (list 'propose k 4)))
  (each actor '(a b) (vote actor q))
  (expect-error 'quorum 'pat 'two (list 'publish q))
  (vote 'c q)
  (set later (publish q))
  (check 4 (threshold))
  (set third-review (run 'author 'third (list 'propose later 6)))
  (each actor '(a b c e) (vote actor third-review))
  (race third-review '(revoke e approve) 'quorum)
  (expect-error 'permission-denied 'e 'new (list 'approve third-review))
  (vote 'd third-review)
  (race third-review '(revoke pat publish) 'permission-denied)
  (check 4 (threshold))
  (rbel/write-text (to-text (list 'passed 'publications k later)) rbel/stdout))
 (do
  (check 4 (threshold))
  (check 23 (tip))
  (check 10 (publish 2))
  (check 23 (tip))
  (expect-error 'id-reuse 'pat '(publish 2) '(publish 11))
  (set recovered (review/fresh))
  (graph-log/reader recovered "log" review/revision)
  (set reader (cwr/open--session recovered 'reader))
  (check nil (cwr/find--record recovered (ref-at 'decision 23) 23))
  (check 'unverified (review/verify (cwr/open--session graph 'guest) 10))
  (each target '(10 15)
    (let result (review/verify reader target)
      (check (- target 1) (record/get result 'parent))
      (check 'pat (record/get result 'publisher))
      (check (if (= target 10) 5 3) (record/get (record/get result 'rule) 'minimum))
      (check (if (= target 10) 3 4) (record/get (record/get result 'after) 'minimum))
      (check (if (= target 10) '(a b c d e) '(a b c)) (record/get result 'counted))
      (check (if (= target 10) '((7 a duplicate)) nil) (record/get result 'excluded))
      (rbel/write-text (to-text result) rbel/stdout)
      (rbel/write-text (list \lf) rbel/stdout)))
  ; Negative tests change only the disposable recovered view.
  (let (at rows requests . indexes) (cwr/get--graph-state recovered)
    (let cell (second recovered)
      ; A synthetic late vote on the same revision cannot repair a missing vote at K.
      (let late (list (ref-at 'invocation 24) 24 '(reader)
                       (record/create 'caller 'a 'command '(approve 2)))
        (bel/xar cell (list 24 (prepend rows late) requests))
        (check '(4 5 6 8 9) (record/get (review/verify reader 10) 'approvals))
        (bel/xar cell (list 24 (prepend (filter rows (function (row)
          (not (= (first row) (ref-at 'invocation 4))))) late) requests))
        (check 'unverified (review/verify reader 10)))
      ; Pat can no longer read the original receipt.
      (let key '(office request pat (publish 2))
        (bel/xar cell (list at (prepend rows (list key at '(admin) (value rows key))) requests))
        (check 'resource-unavailable
          (try problem (review/submit (cwr/open--session recovered 'pat) '(publish 2) '(publish 2))
               problem 'unexpected-success)))
      ; Reader had access at K but no longer sees the policy.
      (bel/xar cell (list at (prepend rows (list review/policy at '(admin) (value rows review/policy))) requests))
      (check 'unverified (review/verify reader 10))
      ; An extra write at publication invalidates the whole explanation.
      (bel/xar cell (list at (prepend rows (list (ref-at 'extra 10) 10 '(reader) nil)) requests))
      (check 'unverified (review/verify reader 10))
      (bel/xar cell (list at rows requests))))
  (rbel/write-text "passed restart, retry, cutoff, restricted and incomplete history" rbel/stdout)))
```
