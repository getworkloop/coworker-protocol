# Prepared graph lookup · 1 ms target (+1 ms buffer)

Load a fresh adventure graph before timing in a separate evaluator. Both cases check the identity of the returned inbox record.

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
