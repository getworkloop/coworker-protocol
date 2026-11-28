# Bel execution intent

## Purpose

Run the Bel code used by the RBel document-edit authority example through the repository launcher.

## Scope

Start with the behavior the example uses, including function definitions and calls, destructuring, quoted values, bindings, string equality, and short-circuit conjunction. Follow the Bel guide and keep the Rust host machinery limited to what is needed to start Bel and provide host I/O. [Bel guide and source](../../areas/rbel/bel.rbel.md)

## Verification

Evaluate the existing `edit-in-scope` rule. Confirm it returns `t` for the granted target and `nil` for the other target. Pair evaluator work with a small example that runs through the real CLI early. [Authority example](../cwp-launch/examples/document-edit/authority.rbel.md) · [RBel document checking](../rbel-document-checking/INTENT.md)
