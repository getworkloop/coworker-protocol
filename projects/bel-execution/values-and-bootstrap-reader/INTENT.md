# Values and bootstrap reader intent

## Purpose

Give the Rust bootstrap a Bel value model and enough reader syntax to load the first Bel source forms.

## Current State

The Rust reader can parse the first probe forms through the launcher. The native and Wasm reader builds agree on those forms, and the pair identity and mutation check passes.

## End State

The bootstrap reader can represent and read the initial forms needed to load the checked-in Bel source.

## Constraints

Represent interned symbols, characters, `nil`, and mutable pairs with stable identity. Use lists of characters for Bel strings. Start with atoms, character literals, lists, dotted pairs, and quotation. Expand the reader as the checked-in source requires it.

## Tradeoffs

Prioritize the syntax needed to load the first definitions over full reader coverage.

## Judgement Guidance

Use the checked-in source to decide which reader forms to add next.

## Escalation Conditions

Raise any proposed change to the value model that would alter Bel identity or string semantics.

## Verification Steps

Run `nil`, `t`, `\a`, and `(join \a nil)` through the repository launcher. Verify that two references to the same pair observe a mutation and that separately allocated pairs have distinct identities. Repeat the launcher probe on native and Wasm builds as the host entry points come up.

## Activation / Revalidation

Use this intent for bootstrap reader work. Revisit it if loading the first definitions requires changing the value model or host boundary.

## Appendix

- [Bel execution intent](../INTENT.md)
- [Evaluation and binding intent](../evaluation-and-binding/INTENT.md)
- [Bel guide and source](../../../areas/rbel/bel.rbel.md)
