# Cold registration from an authoritative current manifest

```rbel code
(namespace nil)
(require "index.rbel.md")
(require "~cwr")
(require "~@/areas/cwp/pack-composition.rbel.md")
(require "~@/areas/cwr/runtime.rbel.md")
(require "~@/areas/cwp/memos/task-entity.rbel.md")
(do
  (set published nil
       graph (planning/create--graph)
       plan (cwr/entity-plan (cwr/get--graph-state graph))
       enabled (cwr/aggregate-rules plan)
       visits 0 predicates 0 fallback 0 maintained 0
       child-reads 0 postings 0 membership 0 summaries 0
       fetch blocks/fetch
       blocks/fetch
       (function (tree path)
         (let value (fetch tree path)
           (if (contains? '(postings reverse) (first path)) (set postings (+ postings 1))
               (contains? '(aggregate aggregate-owner) (first path)) (set summaries (+ summaries 1))
               (identical? t value) (set membership (+ membership 1))
               (and value (character? (first path)) (= 'task (second (first (first value)))))
               (set child-reads (+ child-reads 1)))
           value))
       children cwr/derived-children derive cwr/derive--columns
       cwr/derived-children
       (function (g actor ref at field deps (optional subset))
         (set fallback (+ fallback 1)
              visits (+ visits (if subset (length (first subset)) size)))
         (children g actor ref at field deps subset))
       cwr/derive--columns
       (function (actor def data current visible g ref at deps (optional wanted) (optional path))
         (when wanted (set predicates (+ predicates 1)))
         (derive actor def data current visible g ref at deps wanted path))
       mark (function (phase)
              (rbel/capability "phase"
                (append phase ":" (to-text visits) ":" (to-text predicates)
                  ":" (to-text fallback) ":" (to-text maintained)
                  ":" (to-text child-reads) ":" (to-text postings)
                  ":" (to-text membership) ":" (to-text summaries)))
              (set visits 0 predicates 0 fallback 0 maintained 0
                   child-reads 0 postings 0 membership 0 summaries 0)))
  (when enabled
    (set bit cwr/aggregate-bit
         cwr/aggregate-bit (function (rule owner actor bound entry)
                             (set maintained (+ maintained 1))
                             (bit rule owner actor bound entry))))
  (mark "worker-init")
  (let (version roots schema people permissions project items count baseline)
       (rbel/capability "read-datum" (rbel/capability "manifest" nil))
    (unless (and (= schema (cwr/compiled--schema plan))
                 (= people (record/get (first graph) 'bindings))
                 (= permissions (record/get (first graph) 'grants)))
      (error 'wrong-authority))
    (bel/xar (second graph) (list version nil nil plan roots nil nil))
    (set size count lee (cwr/open--session graph 'lee) sam (cwr/open--session graph 'sam)
         pin (cwp/revision-ref (record/get (record/get planning/publication 'types) 'project))
         query (list 'entity-query '(id uuid) (list pin '(remaining-count integer)))
         bindings (list (list 'id (third project)))
         events nil
         receive (function (status at row)
                   (unless (and (= status 'ok) (= at (+ version (length events))))
                     (error 'wrong-version))
                   (bel/push (record/get row 'remaining-count 'hidden) events)))
    (mark "attach")
    (set stop (cwr/subscribe--entity-query lee '(manage) query bindings receive))
    (unless (and (= events (list size))
                 (= visits (if enabled 0 size)) (= predicates visits)
                 (= fallback (if enabled 0 1)) (= maintained 0)
                 (= child-reads (if enabled 0 (+ size size)))
                 (= postings 0) (= membership 0) (= summaries (if enabled 2 0)))
      (error 'wrong-initial-work))
    (mark (append "subscribe-" (to-text (first events))))
    (each key items
      (cwr/mutate--entity sam key 'complete nil '(work))
      (unless (= (first events) (- size (- (length events) 1))) (error 'wrong-delivery))
      (mark (append "complete-" (to-text (first events)))))
    (unless (= events (list (- size 2) (- size 1) size)) (error 'missed-event))
    (set item (first items) data (third (rest (first (cwr/latest-entry graph item)))))
    (mark "permission-setup")
    (cwr/commit--entities graph (list (list item data '(sam pat))))
    (unless (= 'hidden (first events)) (error 'leak))
    (mark "hide")
    (cwr/commit--entities graph (list (list item data '(lee sam pat))))
    (unless (and (= 5 (length events)) (= (- size 2) (first events))) (error 'restore))
    (mark "restore")
    (stop)
    (mark "verified"))
  nil)
```
