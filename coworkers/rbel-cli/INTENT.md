# RBel CLI intent

## Purpose

Give people and software a stable command-line entry point to run, check, and explore RBel.

## Current State

The repository launcher prints `hi` to stdout for the first Hello World checkpoint. The CLI implementation will live here as it grows.

## End State

`rbel <filename>` runs a document, `rbel check <filename>` checks its examples, and `rbel` starts a REPL. These commands behave consistently on native and Wasm builds.

## Constraints

Keep `coworkers/bin/rbel` as the repository entry point. Define as much CLI behavior in Bel as practical. Keep the bootstrap and host I/O small.

## Judgement Guidance

Use the [language draft](../../areas/rbel/rbel.md) for language behavior and the [active project intent](../../projects/rbel-hello-world/INTENT.md) for milestone-specific decisions.

## Verification Steps

Verify each supported invocation through `coworkers/bin/rbel` as it becomes available. Start with the Hello World stdout checkpoint, then compare native and Wasm behavior as the CLI comes online.
