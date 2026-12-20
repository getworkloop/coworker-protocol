# Coworker Protocol walkthroughs and checks

Run commands from the repository root.

## Schedule a meeting

[The office](../../areas/cwr/scenarios/office/README.md) follows a scheduling
request through a graph, a live AI conversation, delegation and revocation.

## Trace one action

The [Roller lifecycle](../../areas/cwp/text-adventuring/invocation-roller.rbel.md)
shows a request, its invocation, integration selection, a successful outcome,
and a denied attempt through the [in-memory runtime](../../areas/cwr/runtime.rbel.md).
Its executable checks verify inspection and repeated requests do not roll again.

```sh
nix develop -c ./coworkers/bin/rbel areas/cwp/text-adventuring/invocation-roller.rbel.md
```

Run the [software-action failure checks](../../projects/cwp-launch/tests/roller-lifecycle.rbel.md)
for invalid input, routing, executor failures, request conflicts, and graph isolation:

```sh
nix develop -c ./coworkers/bin/rbel projects/cwp-launch/tests/roller-lifecycle.rbel.md
```

## Complete pending work as a person

The [person-backed lifecycle](../../areas/cwp/text-adventuring/invocation-person.rbel.md)
requests a roll without executing it, receives the invocation as its selected
executor, and submits a result. Its checks cover correction, completion, and
submission recovery.

```sh
nix develop -c ./coworkers/bin/rbel areas/cwp/text-adventuring/invocation-person.rbel.md
nix develop -c ./coworkers/bin/rbel projects/cwp-launch/tests/pending-invocations.rbel.md
```

## Assemble an adventure

The [Text Adventuring pack](../../areas/cwp/text-adventuring/pack.rbel.md),
the owner (`you`), [Pocket Monsters setup](../../areas/cwp/text-adventuring/instance-pocket-monster.rbel.md),
and [local adapter bindings](../../areas/cwp/text-adventuring/runtime-bindings.rbel.md)
are separate inputs to `cwr/create--graph`. Assembly validates local configuration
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

The [live Codex setup](../../areas/cwp/text-adventuring/play-pocket-monsters.rbel.md)
is pending. Use the prepared walkthrough above to inspect a watchtower
reply without calling a provider.

## Run Dungeon Crawler

The [Dungeon Crawler walkthrough](../../areas/cwp/text-adventuring/invocation-dungeon-crawler.rbel.md)
uses only the stock coworkers from the same pack, with a chapel crypt scenario.
Pocket Monsters adds its custom @monsterGM after pack instantiation. The dungeon runs a
person-backed opening and a software-backed door check with Roller, then
provides a REPL helper for continuing as a person. No provider is called.

```sh
nix develop -c ./coworkers/bin/rbel areas/cwp/text-adventuring/invocation-dungeon-crawler.rbel.md
nix develop -c ./coworkers/bin/rbel projects/cwp-launch/tests/dungeon-crawler.rbel.md
```

An earlier software game master repeated its door check for other player
moves. The [play transcript](../../projects/cwp-launch/results/dungeon-dogfood-2026-12-03.rbel.md)
records that earlier behavior. Its opening fences come from the saved REPL
session. Use the commands above for the current version. The current handler explains its scope for
unsupported moves. Local REPL submissions were also slow: the recorded warm
run took 95 seconds to load the adventure and about 80 seconds per move.

To reproduce the timing through a real REPL on macOS or another Unix host,
with Python 3 and Nix installed:

```sh
python3 projects/cwp-launch/repro-dungeon-repl.py /tmp/dungeon-repl-timing.json
```

The runner prints each phase's wall time and saves the submissions and output
as JSON. It calls no AI provider. A first run can include building RBel in the
startup time; run again to measure with the cached build.
