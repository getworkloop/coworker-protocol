# Text Adventuring graph intent

## Purpose

Assemble a particular playable adventure from the reusable pack and runtime. Give Pocket Monsters its own identity, ownership, starting scenario, and evolving game state.

## Desired outcome

The host creates a ready Pocket Monsters graph from the Text Adventuring pack, with its starting prompt and resources available for the invocation walkthrough. Dungeon Crawler supplies a second scenario using the same pack and runtime, with its own state.

## Context

A scenario supplies its own resources and starting state. The same runtime and pack can serve more than one scenario.

## Constraints

- Inherit the [Text Adventuring root intent](./INTENT.md).
- Each graph file defines its own scenario prompt and setup directly, without shared scenario-setup code. Both reuse the pack and runtime.
- Assemble the pack-defined `conversations` collection and export its graph-local ref as `pocket-monster/conversations-ref`. The play walkthrough creates the adventure conversation with @you and @gm participating after opening their sessions. Store the scenario prompt as a separate resource available to @gm.
- Establish @you as graph owner. Ownership and the current viewer or acting session remain distinct.
- Use the runtime’s graph namespace and readiness guarantees.
- The first graph is in memory. Do not treat the saved-graph placeholder as implemented persistence.

## Values

Prefer one complete Pocket Monsters scenario over a broad adventure configuration system. Keep a path to later saved-state work without implementing it for this milestone.

Choose the smallest assembly and scenario representation that makes the adventure runnable and inspectable. Let the runtime own lifecycle mechanics and the pack own reusable definitions.

## Risk Tolerance

A new scenario can start over with a fresh graph. Keep the identity, owner and state of an existing adventure intact.

## Escalation Conditions

Raise changes to ownership, scenario scope, or graph identity. Revisit saved-state requirements with the parent workspace intent when persistence work starts.

## Measures

- Assemble Pocket Monsters from the pack and runtime with @you as owner and the intended starting prompt.
- Open @you’s acting session and verify that selecting a viewer does not change ownership.
- Verify play updates this graph’s state and a second adventure remains separate.
- Verify the @gm can read the scenario resource and the conversation created by the play walkthrough before replying to “Let’s play.”
- Make the assembled graph available to its invocation transcript without rerunning completed turns.

## Activation

Applies to adventure assembly and graph-specific state. Follow the [parent project’s activation and review conditions](./INTENT.md#revalidation).

## Revalidation

Revalidate when another scenario or persistent create/open behavior is required.

## Deactivation

This intent is inactive while the parent project is paused or retired.

## Appendix

- [Parent Text Adventuring intent](./INTENT.md)
- [Pocket Monsters graph](./instance-pocket-monster.rbel.md)
- [Dungeon Crawler graph](./instance-dungeon-crawler.rbel.md)
- [Pocket Monsters placeholder](./instances/pocket-monsters.rbel.md)
- [Runtime intent](./runtime-intent.md)
- [Pack intent](./pack-intent.md)
