# Coworker Protocol

Coworker Protocol (CWP) describes how people, AI, and software work together. Pocket Monsters shows how a person, software, and AI can take turns as the same game master.

## Trace one action

The [Roller lifecycle](areas/cwp/text-adventuring/invocation-roller.rbel.md)
shows a request, its invocation, integration selection, a successful outcome,
and a denied attempt through the [in-memory runtime](areas/cwr/runtime.rbel.md).
Its executable checks verify inspection and repeated requests do not roll again.

```sh
nix develop -c ./coworkers/bin/rbel areas/cwp/text-adventuring/invocation-roller.rbel.md
```

Run the [software-action failure checks](projects/cwp-launch/tests/roller-lifecycle.rbel.md)
for invalid input, routing, executor failures, request conflicts, and graph isolation:

```sh
nix develop -c ./coworkers/bin/rbel projects/cwp-launch/tests/roller-lifecycle.rbel.md
```

## Complete pending work as a person

The [person-backed lifecycle](areas/cwp/text-adventuring/invocation-person.rbel.md)
requests a roll without executing it, receives the invocation as its selected
executor, and submits a result. Its checks cover correction, completion, and
submission recovery.

```sh
nix develop -c ./coworkers/bin/rbel areas/cwp/text-adventuring/invocation-person.rbel.md
nix develop -c ./coworkers/bin/rbel projects/cwp-launch/tests/pending-invocations.rbel.md
```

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
