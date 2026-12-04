# Play Dungeon Crawler with Codex

Build the native adapter from the repository root and start the REPL with a
signed-in Codex CLI on PATH:

```sh
nix develop -c cargo build --locked --manifest-path coworkers/rbel-codex/Cargo.toml
export RBEL_CODEX_ADAPTER="$PWD/coworkers/rbel-codex/target/debug/rbel-codex"
nix develop -c ./coworkers/bin/rbel
```

Load this document, then call `(dungeon-crawler/move "Let's play.")`.
Loading creates a graph and conversation, without contacting Codex. Each move
sends this graph's scenario and conversation to Codex. Both adventures can be
loaded in the same REPL; each conversation retains its own thread.

```rbel code=play-dungeon-crawler
(load "instance-dungeon-crawler.rbel.md")
(load "play-session.rbel.md")
(load "codex-live-hook.rbel.md")
(set dungeon-crawler/play (text-adventuring/open-play dungeon-crawler/graph))
(def dungeon-crawler/move (text)
  (text-adventuring/move dungeon-crawler/play text))
(def dungeon-crawler/scene ()
  (std/field (std/field (cwr/read-resource
    (cwr/open-session dungeon-crawler/runtime dungeon-crawler/graph 'gm 'gm-person-integration)
    (cwr/graph-resource-ref dungeon-crawler/graph 'game-state) 'latest '(gm-read-grant)) 'data) 'scene))
```
