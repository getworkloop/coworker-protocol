# Dynamic error binding and graph lookup

Each successful lookup checks the identity of the returned inbox. The final case checks that the caller receives the live error. Timings are milliseconds per call.

```rbel code
(load "../../../../areas/cwp/text-adventuring/instance-dungeon-crawler.rbel.md")
(set bench-gm (cwr/open-session dungeon-crawler/runtime dungeon-crawler/graph
                'gm 'gm-person-integration))
```
```rbel code
(set bench-storage (cadr (cwr/demo-state dungeon-crawler/graph))
     bench-checkpoint (car (cwr/demo-state dungeon-crawler/graph)))
(set bench-first-inbox (get dungeon-crawler/inbox-ref bench-storage))
```
```rbel id=direct example calls=20
(id (cwr/demo-find dungeon-crawler/graph dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox)
=> t
```

```rbel id=dyn-err example calls=20
(dyn err (fn (message) 'caught) (id (cwr/demo-find dungeon-crawler/graph dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox))
=> t
```

```rbel id=dyn-outs example calls=20
(dyn outs nil (id (cwr/demo-find dungeon-crawler/graph dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox))
=> t
```

```rbel id=dyn-control example calls=20
(dyn err (fn (message) 'caught) t)
=> t
```

```rbel id=missing-record example calls=5
(catch (dyn err (fn (message) (throw message)) (cwr/demo-read dungeon-crawler/graph 'gm 'missing-resource bench-checkpoint)))
=> resource-unavailable
```
