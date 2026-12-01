# Text Adventuring invocation intent

## Purpose

Show complete adventure turns and how readers can verify what happened. Make people, software, and AI cooperation concrete through the same GM action contract.

## Current State

The invocation walkthrough has sections for You and the three GM backings. Its executable turns and integration changes remain to be built.

## End State

Readers run a person-backed GM turn, a software-backed turn that asks Roller for a repeatable roll, and an AI-backed turn. They can follow every reply and outcome back to the work that produced it.

## Constraints

- Inherit the [Text Adventuring root intent](./INTENT.md).
- Use the assembled instance and ordinary runtime host functions; select You as current viewer without redefining ownership.
- Store a source message before requesting `respond_to--message`. Keep posting and invocation distinct even if the host combines them.
- Change the GM’s active integration before the software and AI turns, preserving its identity and action contract.
- The software GM uses Roller’s result in its reply. Define the seed and expected result beside the example.
- Preserve authorship, addressing, conversation membership, reply links, invocation links, and outcomes. Inspection must not resend messages or rerun completed work.

## Tradeoffs

Prefer a short, complete chain of observable actions over exhaustive API coverage. Show waiting only where it helps explain a delayed response.

## Judgement Guidance

Sketch the complete REPL interaction before implementing its functions. Use the runtime’s recorded results to explain behavior; keep execution mechanics in the runtime and reusable action definitions in the pack.

## Escalation Conditions

Raise gaps in the host interface, action contracts, or traceability that prevent a complete turn. Resolve walkthrough prose changes with Randall.

## Verification Steps

- Run the person, software, and AI turns in order using the same GM action contract.
- Verify the software GM requests Roller’s action and incorporates the expected result.
- Follow the GM reply to the player’s source message and roll outcome, then the outcome to its invocation and that invocation to its source message.
- Inspect completed records repeatedly and verify no extra messages, invocations, or effects are created.

## Activation / Revalidation

Applies to the end-to-end turn walkthrough. Revalidate when a worked turn reveals a missing runtime operation or protocol relationship.

## Appendix

- [Parent Text Adventuring intent](./INTENT.md)
- [Invocation walkthrough](./invocation-example.rbel.md)
- [Runtime intent](./runtime-intent.md)
- [Instance intent](./instance-intent.md)
- [Pack intent](./pack-intent.md)
