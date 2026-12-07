# Coworker Protocol

[Coworker Protocol (CWP)](areas/cwp/INTENT.md) defines how people, AI, and software work together.
The [Coworker Runtime](areas/cwr/runtime.rbel.md) runs actions and records what happened.
[RBel](areas/rbel/rbel.rbel.md) is a programming language built for people, ai, and software to work together.
An RBel document can explain a rule, define it in executable code, and put a runnable example beside it.

## Try RBel on macOS

[Download RBel for macOS](https://getworkloop.com/download/rbel/mac) and unzip it.
[Download the RBel quickstart document](https://randallb.com/projects/rbel/quickstart.rbel.md)
and save it next to the `rbel` executable. From that folder, run:

```sh
./rbel --eval-with quickstart.rbel.md '(score 5)'
```

The command prints `7`. Change the bonus in the document from `2` to `3` and run it again to get `8`.

## Run Pocket Monsters

A person opens the adventure as the game master. On the next turn, software
takes over the same role and asks a dice roller what happens when you offer a
berry. You can follow the game master's reply back to the stored roll.

[Download the demo source that matches the macOS preview](https://github.com/getworkloop/coworker-protocol/archive/9490e3459f549682ba50de9b13bf793f2c9934bc.zip).
Unzip it next to the extracted `rbel` executable. In Terminal, enter the
extracted `coworker-protocol-…` folder and run:

```sh
../rbel areas/cwp/text-adventuring/invocation-pocket-monster.rbel.md
```

The walkthrough runs in memory and ends with a prepared watchtower reply.
To continue the scene with a live AI game master, follow the
[Codex setup guide](areas/cwp/text-adventuring/play-pocket-monsters.rbel.md).

## Go deeper

- [Why Coworker Protocol](memos/why-coworker-protocol.md): Randall Bennett’s essay on cooperation, authority, and room for judgment.
- [Read the Coworker Protocol draft](areas/cwp/cwp.rbel.md) for the coworker definition.
- [Explore proposed extensions](areas/cwp/proposals.rbel.md) and the criteria for adding them to the core.
- [Open the Pocket Monsters walkthrough](areas/cwp/text-adventuring/invocation-pocket-monster.rbel.md) to follow the messages and roll in the source.
- [Known adventure REPL failures](projects/cwp-launch/regressions/adventure-repl-2026-12-03/README.md), with captured inputs, transcripts, and an opt-in rerun.
- [Run more walkthroughs and checks](projects/cwp-launch/walkthroughs.md), including the dice-roll lifecycle, pack assembly, and Dungeon Crawler.

## Build from source

Use the Nix development shell when working on the repository or running
examples from your checkout. With flakes enabled, run this from the repo root:

```sh
nix develop -c ./coworkers/bin/rbel areas/cwp/text-adventuring/invocation-pocket-monster.rbel.md
```

The [Wasm and native compiler toolchain](packages/rbel/README.md) also lives here.
