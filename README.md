# Coworker Protocol

[Coworker Protocol (CWP)](areas/cwp/INTENT.md) defines how people, AI, and software work together.
The [Coworker Runtime](areas/cwr/runtime.rbel.md) runs actions and records what happened.
[RBel](areas/rbel/rbel.rbel.md) is a programming language built for people, ai, and software to work together.
An RBel document can explain a rule, define it in executable code, and put a runnable example beside it.

## Run Pocket Monsters

A person opens the adventure as the game master. On the next turn, software
takes over the same role and asks a dice roller what happens when you offer a
berry. You can follow the game master's reply back to the stored roll.

With Nix and flakes enabled, run the prepared walkthrough from the repository root:

```sh
nix develop -c ./coworkers/bin/rbel areas/cwp/text-adventuring/invocation-pocket-monster.rbel.md
```

The walkthrough runs in memory and ends with a prepared watchtower reply.
To continue the scene with a live AI game master, follow the
[Codex setup guide](areas/cwp/text-adventuring/play-pocket-monsters.rbel.md).

## Go deeper

- [Read the Coworker Protocol draft](areas/cwp/cwp.rbel.md) to see how requests, grants, and outcomes fit together.
- [Open the Pocket Monsters walkthrough](areas/cwp/text-adventuring/invocation-pocket-monster.rbel.md) to follow the messages and roll in the source.
- [Try RBel](https://randallb.com/projects/rbel#try-rbel) with a downloadable document you can edit and run.
- [Run more walkthroughs and checks](projects/cwp-launch/walkthroughs.md), including the dice-roll lifecycle, pack assembly, and Dungeon Crawler.
