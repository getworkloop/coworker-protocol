# Prepared Dungeon graph benchmark setup

Load a fresh adventure graph, open its GM session, and prepare the inbox record and checkpoint. Both graph benchmark documents use these inputs.

```rbel code
(namespace bench)
(require "~@/areas/cwp/text-adventuring/instance-dungeon-crawler.rbel.md")
(set gm (cwr/open--session dungeon-crawler/graph
          'gm 'gm-person-integration))
```

```rbel code
(set storage (second (cwr/get--graph-state dungeon-crawler/graph))
     checkpoint (bel/car (cwr/get--graph-state dungeon-crawler/graph)))
(set first-inbox (get dungeon-crawler/inbox-ref storage))
(set session-binding (cwr/get--session-binding gm))
(set read-actor (bel/car session-binding))
(set operation 'read-resource
     gm-grants '(gm-read-grant))
(export gm)
(export checkpoint)
(export first-inbox)
(export session-binding)
(export read-actor)
(export operation)
(export gm-grants)
```
