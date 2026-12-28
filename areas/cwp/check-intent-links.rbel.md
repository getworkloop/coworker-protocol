# Can someone trace a scheduling trial to Engineering’s objective?

Run from the repository root with
`projects/rbel-log/target/debug/rbel-log :memory: areas/cwp/check-intent-links.rbel.md`.
The fixture supplies graph-bound UUIDv7 keys and explicit contribution links.
Both directions use the same relations. The crawl also includes a cycle.
A hidden discussion can have a visible relation and a visible discussion
can have a private relation.

```rbel code
(namespace nil)
(require "areas/cwp/intent-links.rbel.md")
(set root "01940000-0000-7000-8000-000000000001")
(set engineering (list root 'intent "01940000-0000-7000-8000-000000000002"))
(set reminder (list root 'intent "01940000-0000-7000-8000-000000000003"))
(set trial (list root 'conversation "01940000-0000-7000-8000-000000000004"))
(set private (list root 'conversation "01940000-0000-7000-8000-000000000005"))
(set first-link (list root 'advances "01940000-0000-7000-8000-000000000006"))
(set second-link (list root 'advances "01940000-0000-7000-8000-000000000007"))
(set third-link (list root 'advances "01940000-0000-7000-8000-000000000008"))
(set cycle (list root 'advances "01940000-0000-7000-8000-000000000009"))
(set shared '(reviewer member))
(set graph (cwr/initialize--graph
  (record/create 'ref root 'runtime_ref 'local 'bindings '((reviewer worker) (member client))
    'grants '((inspect reviewer (read-resource)))
    'resources (list
      (list engineering '((title "Trace each result to its request")) shared)
      (list reminder '((title "Deliver one reminder per request")) shared)
      (list trial '((title "Restart test")) shared)
      (list private '((title "Private trial")) '(reviewer))
      (list first-link (record/create 'work_ref reminder 'intent_ref engineering) shared)
      (list second-link (record/create 'work_ref trial 'intent_ref reminder) '(reviewer))
      (list cycle (record/create 'work_ref engineering 'intent_ref reminder) '(reviewer))
      (list third-link (record/create 'work_ref private 'intent_ref reminder) shared)))))
(set reviewer (cwr/open--session graph 'reviewer))
(set directory (list first-link second-link third-link first-link))
(define-function follow (start direction audience)
  (objectives/intent-links reviewer audience directory start direction))
(set children (follow engineering 'work '(reviewer)))
(set tests (follow (first (first children)) 'work '(reviewer)))
(unless (and (= children (list (list reminder "Deliver one reminder per request")))
             (= tests (list (list trial "Restart test") (list private "Private trial")))
             (= (follow trial 'objectives '(reviewer))
                (list (list reminder "Deliver one reminder per request")))
             (= (follow reminder 'objectives shared)
                (list (list engineering "Trace each result to its request"))))
  (error 'broken-trace))
(unless (and (not (follow engineering 'work nil))
             (not (follow reminder 'work shared))
             (not (follow private 'objectives shared))
             (not (follow trial 'objectives shared))
             (not (follow (list "foreign" 'intent (third engineering)) 'work shared))
             (not (safe (objectives/intent-links (cwr/open--session graph 'member)
                          shared directory engineering 'work))))
  (error 'unexpected-access))
(define-function crawl (start direction audience)
  (map (objectives/intent-links reviewer audience (prepend directory cycle) start direction t) first))
(unless (and (= (crawl engineering 'work '(reviewer)) (list reminder trial private))
             (= (crawl trial 'objectives '(reviewer)) (list reminder engineering))
             (= (crawl engineering 'work shared) (list reminder))
             (not (crawl trial 'objectives shared)))
  (error 'broken-crawl))
(rbel/write-text "Intent traversal checks passed" rbel/stdout)
```
