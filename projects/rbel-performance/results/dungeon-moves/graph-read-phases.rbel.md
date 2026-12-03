# Prepared Dungeon Crawler graph read

Open the GM session on a fresh adventure graph before timing. The empty
inbox at checkpoint zero has a known version and payload.

```rbel code
(load "../../../../areas/cwp/text-adventuring/instance-dungeon-crawler.rbel.md")
(set bench-gm (cwr/open-session dungeon-crawler/runtime dungeon-crawler/graph
                'gm 'gm-person-integration))
```

```rbel id=dungeon-read-resource example
(cwr/read-resource bench-gm dungeon-crawler/inbox-ref 'latest '(gm-read-grant))
=> ((checkpoint_ref (lit num (+ nil (t)) (+ nil (t))))
    (version_ref (lit num (+ nil (t)) (+ nil (t))))
    (data ((items nil))))
```

```rbel code
(set bench-storage (cadr (cwr/demo-state dungeon-crawler/graph))
     bench-checkpoint (car (cwr/demo-state dungeon-crawler/graph)))
(set bench-first-inbox (get dungeon-crawler/inbox-ref bench-storage))
```

```rbel id=session-binding example
(id (cwr/demo-session-binding bench-gm) (cdr (car cwr/demo-sessions)))
=> t
```

```rbel id=authorize example
(id (cadr (cwr/demo-authorize bench-gm 'read-resource '(gm-read-grant))) dungeon-crawler/graph)
=> t
```

```rbel id=find-record example
(id (cwr/demo-find dungeon-crawler/graph dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox)
=> t
```

```rbel id=record-visibility example
(id (cwr/demo-read dungeon-crawler/graph 'gm dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox)
=> t
```

```rbel id=single-get example
(id (get dungeon-crawler/inbox-ref bench-storage) bench-first-inbox)
=> t
```
