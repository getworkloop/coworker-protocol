# Prepared Dungeon graph benchmark setup

Load a fresh adventure graph, open its GM session, and prepare the inbox record and checkpoint. Both graph benchmark documents use these inputs.

```rbel code
(namespace nil)
(load "../cwp/text-adventuring/instance-dungeon-crawler.rbel.md")
(set bench-gm (cwr/open--session dungeon-crawler/runtime dungeon-crawler/graph
                'gm 'gm-person-integration))
```

```rbel code
(set bench-storage (cadr (cwr/get--graph-state dungeon-crawler/graph))
     bench-checkpoint (car (cwr/get--graph-state dungeon-crawler/graph)))
(set bench-first-inbox (get dungeon-crawler/inbox-ref bench-storage))
```
