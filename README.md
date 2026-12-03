# Coworker Protocol

Coworker Protocol (CWP) describes how people, AI, and software work together. Pocket Monsters shows how a person, software, and AI can take turns as the same game master.

[RBel](areas/rbel/rbel.rbel.md) is a programming language built for people, ai, and software to work together. An RBel document can explain a rule, define it in executable code, and put a runnable example beside it.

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

## Assemble an adventure

The [Text Adventuring pack](areas/cwp/text-adventuring/pack.rbel.md),
[Pocket Monsters setup](areas/cwp/text-adventuring/instance-pocket-monster.rbel.md),
and [local adapter bindings](areas/cwp/text-adventuring/runtime-bindings.rbel.md)
are separate inputs to `cwr/create-graph`. Assembly validates local configuration
and creates fresh resources without running adapters.

```sh
nix develop -c ./coworkers/bin/rbel projects/cwp-launch/tests/pack-assembly.rbel.md
```

## Run Pocket Monsters

The prepared walkthrough runs a person-backed opening, a software-backed berry turn with Roller, and a prepared watchtower reply. It shows how to inspect each turn’s records.

From the repository root, run the walkthrough with the Nix development shell.

```sh
nix develop -c ./coworkers/bin/rbel areas/cwp/text-adventuring/invocation-pocket-monster.rbel.md
```

To play the watchtower scene with a live Codex-backed @gm, follow the REPL setup guide. You can take successive moves in one in-memory session. [Play Pocket Monsters with Codex](areas/cwp/text-adventuring/play-pocket-monsters.rbel.md)

## Run Dungeon Crawler

The [Dungeon Crawler walkthrough](areas/cwp/text-adventuring/invocation-dungeon-crawler.rbel.md)
uses the same pack and runtime with a chapel crypt scenario. It runs a
person-backed opening and a software-backed door check with Roller, then
provides a REPL helper for continuing as a person. No provider is called.

```sh
nix develop -c ./coworkers/bin/rbel areas/cwp/text-adventuring/invocation-dungeon-crawler.rbel.md
nix develop -c ./coworkers/bin/rbel projects/cwp-launch/tests/dungeon-crawler.rbel.md
```

The software game master currently repeats its door check for other player
moves. The [play transcript](projects/cwp-launch/results/dungeon-dogfood-2026-12-03.rbel.md)
records that behavior. Local REPL submissions are also slow: the recorded warm
run took 95 seconds to load the adventure and about 80 seconds per move.

To reproduce the timing through a real REPL on macOS or another Unix host,
with Python 3 and Nix installed:

```sh
python3 projects/cwp-launch/repro-dungeon-repl.py /tmp/dungeon-repl-timing.json
```

The runner prints each phase's wall time and saves the submissions and output
as JSON. It calls no AI provider. A first run can include building RBel in the
startup time; run again to measure with the cached build.

- [Pocket Monsters walkthrough](areas/cwp/text-adventuring/invocation-pocket-monster.rbel.md)
- [Coworker Protocol draft](areas/cwp/cwp.rbel.md)
- [RBel CLI and REPL](coworkers/rbel-bootstrap/README.md)
