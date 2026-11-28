# Boot the Bel evaluator intent

## Purpose

Bring up the evaluator written in Bel so it can evaluate an expression using the loaded global environment.

## Current State

The evaluator is checked in as literate Bel source. The evaluation and binding milestone provides the bootstrap needed to load its definitions.

## End State

The checked-in `bel` function evaluates an expression using the loaded global environment and agrees with the bootstrap on shared expressions.

## Constraints

Build on evaluation and binding. Extract the initial executable forms from the checked-in literate source at build time and load definitions in source order. Share the host I/O interface across native and Wasm builds. General document scanning belongs to RBel document checking.

## Tradeoffs

Prioritize bringing up the evaluator over general-purpose document scanning.

## Judgement Guidance

Track which features are required at load time and which can wait until a definition is called.

## Escalation Conditions

Raise a proposed change to the shared host interface or a mismatch that would require redefining Bel behavior.

## Verification Steps

Start the checked-in `bel` function with a loaded global environment. Evaluate the same small expressions through the Rust bootstrap and through `bel` and compare the results. Include a function call that exercises argument binding so the probe goes beyond self-evaluating literals.

## Activation / Revalidation

Use this intent when the bootstrap can load the initial definitions. Revisit it if source extraction or initialization assumptions change.

## Appendix

- [Bel execution intent](../INTENT.md)
- [Evaluation and binding intent](../evaluation-and-binding/INTENT.md)
- [RBel document checking intent](../../rbel-document-checking/INTENT.md)
- [Bel guide and source](../../../areas/rbel/bel.rbel.md)
