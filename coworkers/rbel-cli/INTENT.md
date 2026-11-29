# RBel CLI intent

## Purpose

Give people and software a stable command-line entry point to run, check, and explore RBel.

## Current State

The repository launcher prints `hi` for the Hello World checkpoint and reads a single Bel form with `--read`. The reader probe prints the parsed form.

## End State

`rbel <filename>` runs a document, `rbel check <filename>` checks its examples, and `rbel` starts a REPL. These commands behave consistently on native and Wasm builds.

## Constraints

Keep `coworkers/bin/rbel` as the repository entry point. Define as much CLI behavior in Bel as practical. Keep the bootstrap and host I/O small.

## Tradeoffs

Prioritize a stable, reproducible launcher over expanding the command surface early.

## Judgement Guidance

Use the language draft for language behavior and the linked project intents for milestone-specific decisions.

## Escalation Conditions

Raise changes that would break the repository entry point or require different command behavior on native and Wasm builds.

## Verification Steps

Verify each supported invocation through `coworkers/bin/rbel` as it becomes available. Start with the Hello World stdout checkpoint, then compare native and Wasm behavior as the CLI comes online.

## Activation / Revalidation

Use this intent for changes to the launcher or CLI. Revisit it when the supported command behavior or host boundary changes.

## Appendix

- [Workspace intent](../../INTENT.md)
- [RBel Hello World intent](../../archive/rbel-hello-world/INTENT.md)
- [Bel execution intent](../../archive/bel-execution/INTENT.md)
- [RBel language draft](../../areas/rbel/rbel.rbel.md)
