# Text Adventuring pack intent

## Purpose

Define reusable coworkers, actions, roles, adapters, and integrations for a small adventure. Let different scenarios and @gm implementations share the same cooperation model.

## Current State

The executable pack includes the Roller pack and declares @you, @gm, their action contracts and integrations, and adventure resource templates. CWR validates it with the [Pocket Monsters setup](./instance-pocket-monster.rbel.md) and [local adapter bindings](./runtime-bindings.rbel.md) before returning checkpoint zero. The including pack chooses a namespace for each included pack. Pack inclusion combines in-memory declarations; full CWP schema resolution remains deferred.

## End State

The pack supplies the definitions needed to assemble an adventure with @you, @gm, and a repeatable software Roller. The same @gm identity and response action support person, software, and AI integrations.

## Constraints

- Inherit the [Text Adventuring root intent](./INTENT.md).
- Define dependencies before executable uses and introduce each idea before its code.
- Keep scenario-specific state in the graph and host implementation behavior in the runtime.
- Define the `conversations` collection, its conversation item contract, and supported actions including `create--conversation`. Each graph assembles its own collection; the play walkthrough creates individual conversations within it.
- Packs name adapter bindings; the runtime supplies implementations.
- Treat coworkers equally. Define person, software, and AI execution integrations for the @gm, with person as the default. Each invocation can prefer another integration or require it explicitly without changing the @gm’s identity. Routing is configurable per coworker; the runtime validates and records the executor. Keep execution adapters distinct from communication adapters.
- Define the dice action and repeatable seed behavior clearly enough to verify the software @gm’s use of its result.

## Tradeoffs

Prefer a small set of definitions that supports the complete walkthrough. Avoid general game machinery that the example does not need.

## Judgement Guidance

Choose resource structure and supporting definitions to keep the pack readable and reusable. Preserve coworker identity and action meaning across integrations.

## Escalation Conditions

Raise changes to shared action contracts or coworker identity. Resolve prose/code disagreements with Randall.

## Verification Steps

- Assemble the pack with resolvable resources and required adapter bindings.
- Verify the graph can reuse the definitions without embedding its scenario state in the pack.
- Verify person, software, and AI integrations use the same @gm identity and response contract.
- Verify Roller produces the defined result for the example’s seed.

## Activation / Revalidation

Applies to reusable Text Adventuring definitions. Revalidate when another scenario or integration reveals a missing shared capability.

## Appendix

- [Parent Text Adventuring intent](./INTENT.md)
- [Pack walkthrough](./pack.rbel.md)
- [CWP definitions](../cwp.rbel.md)
- [Graph intent](./instance-intent.md)
