# Play Dungeon Crawler with Codex

**Pending** until live Codex turns are reworked.

From the repository root, start the REPL with a signed-in Codex CLI on PATH.

```sh
nix develop -c ./coworkers/bin/rbel
```

Load this document, then call `(dungeon-crawler/move "Let's play.")`.
Loading creates a graph and conversation, without contacting Codex. Each move
sends this graph's scenario and conversation to Codex. Both adventures can be
loaded in the same REPL; each conversation retains its own thread. Call `(codex/shutdown)` to stop the app-server.

```rbel code=play-dungeon-crawler pending
(load "instance-dungeon-crawler.rbel.md")
(load "play-session.rbel.md")
(load "private-gm-notes.rbel.md")
(set dungeon-crawler/play (text-adventuring/open-play dungeon-crawler/graph))
(def dungeon-crawler/move (text)
  (text-adventuring/move dungeon-crawler/play text))
(def dungeon-crawler/scene ()
  (record/get (record/get (cwr/read--resource
    (cwr/open--session dungeon-crawler/runtime dungeon-crawler/graph 'gm 'gm-person-integration)
    (cwr/get--graph-resource-ref dungeon-crawler/graph 'game-state) 'latest '(gm-read-grant)) 'data) 'scene))
```
