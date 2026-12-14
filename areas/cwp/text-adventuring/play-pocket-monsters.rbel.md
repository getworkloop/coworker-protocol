# Play Pocket Monsters with Codex

**Pending** until live Codex turns are reworked.

From the repository root, start the REPL with a signed-in Codex CLI on PATH.

```sh
nix develop -c ./coworkers/bin/rbel
```

Load this document, then call `(pocket-monster/move "Let's play.")`.
Loading creates a graph and conversation, without contacting Codex. Each move
sends this graph's scenario and conversation to Codex. Both adventures can be
loaded in the same REPL; each conversation retains its own thread. Call `(codex/shutdown)` to stop the app-server.

```rbel code=play-pocket-monsters pending
(load "instance-pocket-monster.rbel.md")
(load "play-session.rbel.md")
(load "private-gm-notes.rbel.md")
(set pocket-monster/play (text-adventuring/open-play pocket-monster/graph))
(def pocket-monster/move (text)
  (text-adventuring/move pocket-monster/play text))
(def pocket-monster/scene ()
  (record/get (record/get (cwr/read--resource
    (cwr/open--session pocket-monster/runtime pocket-monster/graph 'gm 'gm-person-integration)
    (cwr/get--graph-resource-ref pocket-monster/graph 'game-state) 'latest '(gm-read-grant)) 'data) 'scene))
```
