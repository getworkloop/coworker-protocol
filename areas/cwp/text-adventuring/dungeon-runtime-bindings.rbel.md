# Shared Dungeon Crawler bindings

Dungeon Crawler uses the stock host adapter registrations. Dungeon rules and
narration live in the scenario; @gm executes the software rule.

```rbel code=shared-dungeon-adapters
(namespace nil)
(load "runtime-bindings.rbel.md")
(set dungeon-crawler/local-adapters text-adventuring/local-adapters)
```
