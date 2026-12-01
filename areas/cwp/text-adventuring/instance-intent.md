# Text Adventuring instance intent

## Purpose

Assemble a particular playable adventure from the reusable pack and runtime. Give Pocket Monsters its own identity, ownership, starting scenario, and evolving game state.

## Current State

The instance walkthrough establishes You™ as graph owner. The Pocket Monsters saved-instance file is a title-only placeholder; saved-state format and persistence remain deferred.

## End State

The host creates a ready Pocket Monsters graph instance from the Text Adventuring pack, with its starting prompt and resources available for the invocation walkthrough. Dungeon Crawler supplies a second scenario using the same pack and runtime, with its own state.

## Constraints

- Inherit the [Text Adventuring root intent](./INTENT.md).
- Each instance file defines its own scenario prompt and setup directly, without shared scenario-setup code. Both reuse the pack and runtime.
- Create one adventure conversation with You™ and the GM™ already participating. Store the scenario prompt as a separate resource available to the GM™; the conversation begins when You™ post “Let’s play.”
- Establish You™ as graph owner. Ownership and the current viewer or acting session remain distinct.
- Use the runtime’s instance namespace and readiness guarantees.
- The first instance is in memory. Do not treat the saved-instance placeholder as implemented persistence.

## Tradeoffs

Prefer one complete Pocket Monsters scenario over a broad adventure configuration system. Keep a path to later saved-state work without implementing it for this milestone.

## Judgement Guidance

Choose the smallest assembly and scenario representation that makes the adventure runnable and inspectable. Let the runtime own lifecycle mechanics and the pack own reusable definitions.

## Escalation Conditions

Raise changes to ownership, scenario scope, or instance identity. Revisit saved-state requirements with the parent workspace intent when persistence work starts.

## Verification Steps

- Assemble Pocket Monsters from the pack and runtime with You™ as owner and the intended starting prompt.
- Open You™’s acting session and verify that selecting a viewer does not change ownership.
- Verify play updates this instance’s state and a second adventure remains separate.
- Verify the GM™ can read the scenario resource and the ready conversation before replying to “Let’s play.”
- Make the assembled instance available to its invocation transcript without rerunning completed turns.

## Activation / Revalidation

Applies to adventure assembly and instance-specific state. Revalidate when another scenario or persistent create/open behavior is required.

## Appendix

- [Parent Text Adventuring intent](./INTENT.md)
- [Pocket Monsters instance](./instance-pocket-monster.rbel.md)
- [Dungeon Crawler instance](./instance-dungeon-crawler.rbel.md)
- [Pocket Monsters placeholder](./instances/pocket-monsters.rbel.md)
- [Runtime intent](./runtime-intent.md)
- [Pack intent](./pack-intent.md)
