# Dungeon Crawler graph

This adventure uses only the stock @you, @gm, and Roller coworkers.
The stock @gm supports person, software, and AI integrations.
Loading this document assembles checkpoint zero without starting game turns.

```rbel code=dungeon-setup
(namespace nil)
(load "runtime-demo.rbel.md")
(load "pack.rbel.md")
(load "runtime-bindings.rbel.md")
(load "graph-setup.rbel.md")
(load "instances/dungeon-crawler-scenario.rbel.md")
(set dungeon-crawler/runtime 'dungeon-runtime)
(set dungeon-crawler/setup
  (text-adventuring/setup 'dungeon-crawler dungeon-crawler/runtime
    text-adventuring/dungeon-crawler/scenario))
(set dungeon-crawler/graph
  (cwr/create--graph text-adventuring/pack (record/get dungeon-crawler/setup 'owner_ref) dungeon-crawler/setup text-adventuring/local-adapters))
(set dungeon-crawler/conversations-ref (cwr/get--graph-resource-ref dungeon-crawler/graph 'conversations))
(set dungeon-crawler/inbox-ref (cwr/get--graph-resource-ref dungeon-crawler/graph 'gm-inbox))
(set dungeon-crawler/scenario-ref (cwr/get--graph-resource-ref dungeon-crawler/graph 'scenario))
(set dungeon-crawler/game-state-ref (cwr/get--graph-resource-ref dungeon-crawler/graph 'game-state))
```
