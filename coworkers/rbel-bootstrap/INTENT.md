# RBel CLI intent

## Purpose

Give people and software a stable command-line entry point to run, check, and explore RBel.

## Desired outcome

`rbel <filename>` runs a document and `rbel` starts a REPL. These commands behave consistently on native and Wasm builds.

## Context

The repository launcher serves both interactive use and scripts. Callers depend on its command names, output and exit status.

## Constraints

Keep `coworkers/bin/rbel` as the repository entry point. Define as much CLI behavior in Bel as practical. Keep the bootstrap and host I/O small.

## Values

Prioritize a stable, reproducible launcher over expanding the command surface early.

Use the language draft for language behavior and the linked project intents for milestone-specific decisions.

## Risk Tolerance

Try launcher changes in a local build. Protect scripts that depend on the existing command and consistent results across hosts.

## Escalation Conditions

Raise changes that would break the repository entry point or require different command behavior on native and Wasm builds.

## Measures

Verify each supported invocation through `coworkers/bin/rbel` as it becomes available. Start with the Hello World stdout checkpoint, then compare native and Wasm behavior as the CLI comes online.

## Activation

Use this intent for changes to the launcher or CLI.

## Revalidation

Revisit it when the supported command behavior or host boundary changes.

## Deactivation

This intent applies while the repository supports this CLI.

## Appendix

- [Workspace intent](../../INTENT.protected.rbel.md)
- [RBel Hello World intent](../../archive/rbel-hello-world/INTENT.md)
- [Bel execution intent](../../archive/bel-execution/INTENT.md)
- [RBel language draft](../../areas/rbel/rbel.rbel.md)
