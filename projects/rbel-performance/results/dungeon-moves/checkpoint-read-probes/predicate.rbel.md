# Fresh graph checkpoint-zero read component diagnostics

```rbel code
(load "../cwp/text-adventuring/instance-dungeon-crawler.rbel.md")
(set bench-gm (cwr/open-session dungeon-crawler/runtime dungeon-crawler/graph
                'gm 'gm-person-integration))
```

```rbel code
(set bench-storage (cadr (cwr/demo-state dungeon-crawler/graph))
     bench-checkpoint (car (cwr/demo-state dungeon-crawler/graph)))
(set bench-first-inbox (get dungeon-crawler/inbox-ref bench-storage))
```

```rbel code
(set probe/actor (car (cwr/demo-session-binding bench-gm))
     probe/version (cadr bench-first-inbox)
     probe/latest (car (cwr/demo-state dungeon-crawler/graph))
     probe/zero (lit num (+ nil (t)) (+ nil (t)))
     probe/data (car (cdr (cdr (cdr bench-first-inbox)))))
(if (and (id probe/actor 'gm)
         (= probe/version probe/zero)
         (= bench-checkpoint probe/zero)
         (= probe/latest probe/zero)
         (= probe/data '((items nil))))
    t (err 'unexpected-prepared-graph-state))
(set probe/envelope (cwr/read-resource bench-gm dungeon-crawler/inbox-ref 'latest '(gm-read-grant)))
(if (and (id (std/field probe/envelope 'checkpoint_ref) bench-checkpoint)
         (id (std/field probe/envelope 'version_ref) probe/version)
         (id (std/field probe/envelope 'data) probe/data))
    t (err 'read-envelope-lost-prepared-field-identity))
```

```rbel code
(def probe/capture-find-predicate (instance ref checkpoint)
  (fn ((record-ref version readers data))
    (and (= ref record-ref) (<= version checkpoint))))
(set probe/find-predicate (probe/capture-find-predicate dungeon-crawler/graph dungeon-crawler/inbox-ref bench-checkpoint)
     probe/nonmatching-record (get dungeon-crawler/conversations-ref bench-storage))
(if (and probe/nonmatching-record
         (no (= (car probe/nonmatching-record) dungeon-crawler/inbox-ref)))
    t (err 'invalid-nonmatching-prepared-record))
```

```rbel id=prepared-find-predicate-matching-lock-err example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (probe/find-predicate bench-first-inbox)))
=> t
```

```rbel id=prepared-find-predicate-nonmatching-lock-err example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (probe/find-predicate probe/nonmatching-record)))
=> nil
```

