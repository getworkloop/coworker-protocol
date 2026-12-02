# Coworker Protocol

Coworker Protocol (CWP) describes how people, AI, and software work together. Pocket Monsters shows how a person, software, and AI can take turns as the same game master.

## Run Pocket Monsters

The prepared walkthrough runs a person-backed opening, a software-backed berry turn with Roller, and a prepared watchtower reply. It shows how to inspect each turn’s records.

From the repository root, run the walkthrough with the Nix development shell.

```sh
nix develop -c ./coworkers/bin/rbel areas/cwp/text-adventuring/invocation-pocket-monster.rbel.md
```

To play the watchtower scene with a live Codex-backed @gm, follow the REPL setup guide. You can take successive moves in one in-memory session. [Play Pocket Monsters with Codex](areas/cwp/text-adventuring/play-pocket-monsters.rbel.md)

- [Pocket Monsters walkthrough](areas/cwp/text-adventuring/invocation-pocket-monster.rbel.md)
- [Coworker Protocol draft](areas/cwp/cwp.rbel.md)
- [RBel CLI and REPL](coworkers/rbel-bootstrap/README.md)
