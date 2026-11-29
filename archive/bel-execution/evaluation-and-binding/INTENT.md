# Evaluation and binding intent

## Purpose

Load and run the first checked-in Bel definitions with the Rust bootstrap.

## Current State

The launcher has a reader probe. The checked-in Bel source starts with `no` and `atom`, which provide small checks for argument binding and primitive dispatch.

## End State

The Rust bootstrap loads and calls the initial checked-in definitions, binds destructured arguments, and expands a macro before evaluating the resulting form.

## Constraints

Build on the bootstrap reader. Support global and lexical bindings, closure calls, parameter binding, and the primitives and special forms needed by the initial source. Follow the guide’s bootstrap treatment of `set`, `def`, and `mac`.

## Tradeoffs

Prioritize loading real definitions in source order over adding unrelated evaluator features.

## Judgement Guidance

Start with `no` and `atom`. Extend macro expansion and parameter destructuring as the source requires them.

## Escalation Conditions

Raise any source incompatibility that would require changing Bel evaluation semantics or expanding the Rust host beyond the parent intent.

## Verification Steps

Load actual definitions from the checked-in Bel source and call a function with a destructured argument. Run a macro with an unselected branch that would fail if evaluated and confirm the call succeeds.

## Activation / Revalidation

Use this intent as the reader begins loading definitions. Revisit it if the source requires a different bootstrap approach.

## Appendix

- [Bel execution intent](../INTENT.md)
- [Values and bootstrap reader intent](../values-and-bootstrap-reader/INTENT.md)
- [Boot the Bel evaluator intent](../boot-bel-evaluator/INTENT.md)
- [Bel guide and source](../../../areas/rbel/bel.rbel.md)
