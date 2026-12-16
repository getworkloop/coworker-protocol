# Bel execution intent

## Purpose

Run the Bel code used by the RBel document-edit authority example through the repository launcher.

## Current State

The repository launcher prints the Hello World greeting and can read a small Bel expression with `--read`. The checked-in Bel source includes an evaluator, and the document-edit authority example supplies the rule and expected results.

## End State

A coworker can run the existing document-edit scope rule through the repository launcher using the bootstrapped Bel evaluator. The rule returns `t` for the granted document and `nil` for the other document.

## Constraints

Follow the Bel guide for value and evaluation semantics. Keep Rust limited to the bootstrap and host I/O needed to start Bel. Share the host interface across native and Wasm builds. General RBel document scanning is covered by the related document-checking intent.

## Tradeoffs

Prioritize loading the checked-in evaluator and running the authority example over broad language coverage or performance. Keep early checks small enough to run through the real launcher as the bootstrap develops.

## Judgement Guidance

Use the checked-in source to decide when to extend the bootstrap. Start with the forms it needs to load and the behavior the example exercises, including function calls, destructuring, quotation, bindings, string equality, and short-circuit conjunction. Prefer Bel for behavior that can run once the initial definitions are loaded.

## Escalation Conditions

Raise decisions that would materially change the example's expected results, Bel semantics, or the division of responsibility between Bel and the Rust host.

## Verification Steps

1. Read a small Bel expression through the repository launcher and confirm the result preserves its structure.
2. Compare the bootstrap and the loaded Bel evaluator on shared expressions, including a function call that exercises parameter binding.
3. Run the existing `edit-in-scope` rule and confirm `t` for `team-meeting.md` and `nil` for `other-meeting.md`. Compare native and Wasm results as both entry points become available.

## Activation / Revalidation

Use this intent for the Bel execution milestone. Revisit it if the checked-in source or the authority example reveals a gap that changes the intended outcome, the host boundary, or the evidence needed to establish success.

## Appendix

- [Workspace intent](../../INTENT.protected.rbel.md)
- [Bel guide and source](../../areas/rbel/bel.rbel.md)
- [Authority example](../../projects/cwp-launch/examples/document-edit/trace.rbel.md)
- [RBel document checking intent](../rbel-document-checking/INTENT.md)
- [CWP document edit walkthrough intent](../../projects/cwp-launch/document-edit-walkthrough/INTENT.md)

### Subprojects

1. [Values and bootstrap reader](values-and-bootstrap-reader/INTENT.md) establishes the value model and reads the first expressions through the launcher.
2. [Evaluation and binding](evaluation-and-binding/INTENT.md) loads and runs the first definitions from the checked-in Bel source.
3. [Boot the Bel evaluator](boot-bel-evaluator/INTENT.md) brings up the evaluator written in Bel and checks it against the bootstrap on shared expressions.
4. [Run the authority example](run-authority-example/INTENT.md) verifies both document targets with the bootstrapped evaluator.
