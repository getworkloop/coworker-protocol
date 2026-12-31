# Compare the pinned count with a full authorized projection

Run `CWR_AUTHORIZED_AGGREGATES=1 coworkers/bin/rbel test --dir areas/cwr authorized-aggregate live-derived-count`.
The control uses the same rows and schema with the physical table removed.
Use an identity query so the one-shot evaluator never constructs the
per-listener contribution index.

```rbel example=authorized-aggregate
(do
  (require "~@/areas/cwp/memos/task-entity.rbel.md")
  (set graph (planning/create--graph)
       config (first graph)
       initial (cwr/get--graph-state graph)
       enabled (cwr/aggregate-rules (cwr/entity-plan initial))
       project '(release project "01940000-0000-7000-8000-000000000032")
       other '(release project "01940000-0000-7000-8000-000000000033")
       a '(release task "01940000-0000-7000-8000-000000000031")
       b '(release task "01940000-0000-7000-8000-000000000034")
       pin (cwp/revision-ref (record/get (record/get planning/publication 'types) 'project))
       query (list 'entity-query '(id uuid) (list pin '(remaining-count integer)))
       keys (list (list 'id (third project)))
       people '(lee sam pat)
       owner (function (id refs readers)
               (list id (record/create 'name "Release" 'backlog refs) readers))
       data (record/create 'manager 'lee 'assignee 'sam 'reviewer 'pat
                           'status 'assigned 'summary "Draft" 'project project)
       read (function (session grants)
              (cwr/execute--entity-query session grants query keys))
       lee (cwr/open--session graph 'lee)
       sam (cwr/open--session graph 'sam)
       compare (function ()
                 (with (state (cwr/get--graph-state graph)
                        scan (append (take state 3) (list (take (cwr/entity-plan state) 5))
                                     (drop state 4))
                        oracle (list (first graph) (list scan)))
                   (each (actor grant) '((lee manage) (sam work) (pat review))
                     (unless (= (read (cwr/open--session graph actor) (list grant))
                                (read (cwr/open--session oracle actor) (list grant)))
                       (error 'scan-divergence)))
                   (record/get (read lee '(manage)) 'remaining-count 'hidden)))
       write (function (rows) (cwr/commit--entities graph rows) (compare)))
  (when (and (= "1" (safe (rbel/getenv "CWR_AUTHORIZED_AGGREGATES"))) (not enabled))
    (error 'plan-missing))
  ; Both directions can arrive in either order with no listeners.
  (list (write (list (owner project (list a) people) (owner other nil people)))
        (write (list (list a data people)))
        (write (list (owner project (list 'append-link b) people) (list b data people)))
        (write (list (list b (record/with data 'project other) people)))
        (write (list (list b data people)))
        (write (list (owner project (list a b a) people)))
        (write (list (owner project (list a b) people)))))
=> (hidden 1 2 hidden 2 3 2)

; A held view expires on a commit. Registration after that commit must
; deliver the new checkpoint even when the old pin remains reachable.
(do
  (set prior (cwr/get--graph-state graph)
       view (cwr/open--entity-index lee '(manage))
       events nil
       before (read lee '(manage)))
  (write (list (list a data '(sam pat))))
  (set cancel (cwr/subscribe--entity-query lee '(manage) query keys
                 (function (status at value) (bel/push (list status at value) events))))
  (list before (try reason (view 'read project) reason 'stale)
        (get 'remaining-count (record/get (cwr/read--resource-version lee project 7 '(manage)) 'data))
        events))
=> (((remaining-count 2)) stale-entity-index nil ((ok 8 nil)))

(do
  (write (list (list a data people)))
  (cwr/mutate--entity sam a 'complete nil '(work))
  (set after (compare)
       historical (record/get (record/get (cwr/read--resource-version lee project 7 '(manage)) 'data)
                               'remaining-count))
  (bel/xar graph (record/with config 'grants nil))
  (cwr/commit--entities graph (list (owner other nil people)))
  (bel/xar graph config)
  (write (list (list a data people)))
  (cancel)
  (list after historical (reverse events)
        (try reason (read lee '(work)) reason 'unexpected)))
=> (1 2 ((ok 8 nil) (ok 9 ((remaining-count 2))) (ok 10 ((remaining-count 1)))
         (unavailable 11 nil)) permission-denied)

; Dropping a binding invalidates the bound-reader assumption even
; with the same session, grant and graph checkpoint. Repair the binding,
; replace the audience, and replay the full prefix in a fresh graph.
(do
  (bel/xar graph (record/with config 'bindings '((sam sam) (pat pat))))
  (set unavailable (read lee '(manage)))
  (bel/xar graph config)
  (write (list (owner project (list a b) '(sam pat))))
  (set denied (read lee '(manage)))
  (write (list (owner project (list a b) people)))
  (set replay (planning/create--graph)
       state (cwr/index--changes 'release (list 0 nil nil (cwr/entity-plan (cwr/get--graph-state replay)))
               (take (cwr/get--graph-state graph) 3) (record/get config 'bindings)))
  (bel/xar (second replay) state)
  (list unavailable denied (read (cwr/open--session replay 'lee) '(manage))
        (read (cwr/open--session replay 'pat) '(review))))
=> (nil nil ((remaining-count 2)) nil)
```
