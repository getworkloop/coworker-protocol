# Shared Dungeon Crawler bindings

Dungeon Crawler uses the stock host adapter registrations. Dungeon rules and
narration live in the scenario; @gm executes the software rule.

```rbel code=shared-dungeon-adapters
(namespace dungeon-crawler)
(require "runtime-bindings.rbel.md")
(set local-adapters text-adventuring/local-adapters)
(export local-adapters)
```
