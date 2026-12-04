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

```rbel id=find-plain example calls=20
(id (cwr/demo-find dungeon-crawler/graph dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox)
=> t
```

```rbel id=find-err-only example calls=20
(dyn err (fn (message) 'caught) (id (cwr/demo-find dungeon-crawler/graph dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox))
=> t
```

```rbel id=find-lock-err example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (id (cwr/demo-find dungeon-crawler/graph dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox)))
=> t
```

```rbel id=demo-read-plain example calls=20
(id (cwr/demo-read dungeon-crawler/graph probe/actor dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox)
=> t
```

```rbel id=demo-read-lock-err example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (id (cwr/demo-read dungeon-crawler/graph probe/actor dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox)))
=> t
```

```rbel id=read-resource-latest-plain example calls=20
(cwr/read-resource bench-gm dungeon-crawler/inbox-ref 'latest '(gm-read-grant))
=> ((checkpoint_ref (lit num (+ nil (t)) (+ nil (t)))) (version_ref (lit num (+ nil (t)) (+ nil (t)))) (data ((items nil))))
```

```rbel id=read-resource-latest-lock-err example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (cwr/read-resource bench-gm dungeon-crawler/inbox-ref 'latest '(gm-read-grant))))
=> ((checkpoint_ref (lit num (+ nil (t)) (+ nil (t)))) (version_ref (lit num (+ nil (t)) (+ nil (t)))) (data ((items nil))))
```

```rbel id=read-resource-exact-lock-err example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (cwr/read-resource bench-gm dungeon-crawler/inbox-ref bench-checkpoint '(gm-read-grant))))
=> ((checkpoint_ref (lit num (+ nil (t)) (+ nil (t)))) (version_ref (lit num (+ nil (t)) (+ nil (t)))) (data ((items nil))))
```

```rbel id=record-version-lte-checkpoint-plain example calls=20
(<= probe/version bench-checkpoint)
=> t
```

```rbel id=record-version-lte-checkpoint-lock-err example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (<= probe/version bench-checkpoint)))
=> t
```

```rbel id=zero-lte-checkpoint-lte-latest-plain example calls=20
(<= probe/zero bench-checkpoint probe/latest)
=> t
```

```rbel id=zero-lte-checkpoint-lte-latest-lock-err example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (<= probe/zero bench-checkpoint probe/latest)))
=> t
```

