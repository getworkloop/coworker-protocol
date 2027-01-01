# Keep RBel state available to TypeScript

## Purpose

Let TypeScript applications run stateful RBel programs across calls.

## Desired outcome

A TypeScript application should be able to load a program, call it again
later and continue with the state the program created.

## Context

[Hello Assistant](../../../cwr/scenarios/hello-assistant.rbel.md) opens a
conversation when it loads. The next call should find that conversation
without running setup again.

## Constraints

The application chooses which documents to supply and when to close the
evaluator. RBel resolves imports and controls namespaces and exports.
Applications can share compiled Wasm while keeping each workspace’s
bindings private. User text must survive the round trip as data, including
quotes, newlines and Unicode.

## Values

When choosing what to reuse, share the cost of compiling Wasm and keep each
workspace in control of its own evaluator and bindings.

## Risk Tolerance

Pay the cost of a fresh evaluator when reuse could expose another
workspace’s state. Repeated calls in the same session must retain state.

## Escalation Conditions

Follow the [RBel escalation conditions](../../INTENT.protected.rbel.md#escalation-conditions)
if a host change would alter how programs resolve imports or retain state.

## Measures

The [session tests](test.ts) read the conversation twice, check that examples
stay inert and verify that a second evaluator cannot see private bindings.
A missing import should identify the path the host needs to supply.

## Activation

Use this intent for the TypeScript evaluator and its workspace lifetime.

## Revalidation

Recheck when import resolution, evaluator reuse or workspace isolation changes.

## Deactivation

Retire it when this integration is replaced or withdrawn.

## Appendix

[RBel intent](../../INTENT.protected.rbel.md)
