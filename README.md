# Coworker Protocol

Coworker Protocol (CWP) describes how people, AI, and software work together. The Pocket Monsters walkthrough shows two ways to run the same game master and lets you inspect what happened after each turn.

## Run Pocket Monsters

The first turn uses a person as @gm. In the second, @gm’s software integration asks Roller for a repeatable die roll and links that outcome in its reply. The demo keeps the adventure in memory. A live AI turn is planned.

From the repository root, run the walkthrough with the Nix development shell.

```sh
nix develop -c ./coworkers/bin/rbel areas/cwp/text-adventuring/invocation-pocket-monster.rbel.md
```

- [Pocket Monsters walkthrough](areas/cwp/text-adventuring/invocation-pocket-monster.rbel.md)
- [Coworker Protocol draft](areas/cwp/cwp.rbel.md)
- [RBel CLI and REPL](coworkers/rbel-bootstrap/README.md)
