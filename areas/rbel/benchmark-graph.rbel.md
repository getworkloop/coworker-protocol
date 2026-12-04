# Prepared graph lookup · 1 ms target (+1 ms buffer)

Load a fresh adventure graph before timing in a separate evaluator. The record lookup cases check the identity of the returned inbox record.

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
```rbel id=dungeon-find-record example calls=20
(id (cwr/demo-find dungeon-crawler/graph dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox)
=> t
```

```rbel id=dungeon-find-record-dynamic-err example calls=20
(dyn err (fn (message) 'caught) (id (cwr/demo-find dungeon-crawler/graph dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox))
=> t
```

## Session binding

Prepare the expected session binding before timing. Check the identity of the returned binding under the lock and error handler used by Dungeon moves.

```rbel code
(set bench-session-binding (cwr/demo-session-binding bench-gm))
```

```rbel id=dungeon-session-binding-dynamic example calls=20
(dyn lock t (dyn err (fn (message) 'caught)
  (id (cwr/demo-session-binding bench-gm) bench-session-binding)))
=> t
```


## Prepared record and authorized resource reads

Use the same Dungeon lock and returning error handler as the moves. The
fresh graph's inbox is at checkpoint zero. The finder and reader checks
require the actual stored record by identity. The authorized read checks
the returned checkpoint, version, and empty inbox payload.

```rbel code
(set bench-read-actor (car (cwr/demo-session-binding bench-gm)))
```

```rbel id=dungeon-find-record-lock-err example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (id (cwr/demo-find dungeon-crawler/graph dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox)))
=> t
```

```rbel id=dungeon-demo-read-lock-err example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (id (cwr/demo-read dungeon-crawler/graph bench-read-actor dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox)))
=> t
```

```rbel id=dungeon-read-resource-lock-err example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (cwr/read-resource bench-gm dungeon-crawler/inbox-ref 'latest '(gm-read-grant))))
=> ((checkpoint_ref (lit num (+ nil (t)) (+ nil (t)))) (version_ref (lit num (+ nil (t)) (+ nil (t)))) (data ((items nil))))
```


## GM authorization acceptance

Check the GM read-resource grant under the Dungeon lock and error handler.
The result verifies the authorized actor and original graph identity. Reuse
the existing GM session at the front of the session list.

```rbel code
(set auth/gm bench-gm
     auth/operation 'read-resource
     auth/gm-grants '(gm-read-grant))
```

```rbel id=authorize-gm-read-resource-lock-err example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (let (actor instance) (cwr/demo-authorize auth/gm auth/operation auth/gm-grants) (list actor (id instance dungeon-crawler/graph)))))
=> (gm t)
```
