# Coworker Protocol workspace intent

## Purpose

Build the Coworker Protocol (CWP) so people, AI, and deterministic software can work together as coworkers. Give them a common way to understand the purpose of work, delegate and receive authority, use judgment within that authority, and verify what happened.

## First Priority

Make [Text Adventuring](areas/cwp/text-adventuring/pack.rbel.md), the Dungeons & Dragons–style example, the first CWP milestone and introduction for new readers. Introduce a game master backed by a person first, then software, then AI, preserving the GM's coworker identity and action contract.

Define the reusable game machinery in the [pack](areas/cwp/text-adventuring/pack.rbel.md), create a session in the [instance](areas/cwp/text-adventuring/instance.rbel.md), and run the turns in the [invocation example](areas/cwp/text-adventuring/invocation-example.rbel.md). The software-backed GM asks Roller for a repeatable dice roll and uses the outcome in its reply. Readers can inspect completed messages, invocations, and outcomes without replaying the work.

The first adventure is **Pocket Monsters**, a Pokémon-like setting for creature collecting and exploration. Its starting prompt establishes the adventure; its saved graph records how play develops. Store that state as an RBel document at [instances/pocket-monsters.rbel.md](areas/cwp/text-adventuring/instances/pocket-monsters.rbel.md). Future adventures can supply other starting prompts while reusing the Text Adventuring coworkers and action contracts.

## Current State

- The CWP draft explains the cooperation model, introduces resource addressing, and outlines the core protocol definitions. Several of those definitions are still stubs.
- The RBel draft describes the literate language conventions and includes an executable document scanner with verification examples. The workspace also contains the Bel guide and source it builds on.
- Text Adventuring has introductory prose and a structure split into pack, instance, and invocation example. Its executable definitions and turns still need to be built. The earlier runtime implementation has been cleared; integration switching and the owner/viewer distinction are recorded in the [scratchpad](areas/cwp/text-adventuring/scratchpad.rbel.md) for later.

- The Pocket Monsters saved-instance file exists as a title-only placeholder. The saved-state format, persistence, and create/open operations remain to be implemented.

## End State

People, AI, and software can collaborate through the same protocol. A coworker can receive a request, understand the intent and scope of its authority, choose an approach within that scope, and produce an outcome that others can verify. Another coworker can trace that outcome to the actor, the request, and the authority under which the action was taken.

RBel gives coworkers a shared source for the reasoning behind protocol definitions, their executable behavior, and examples that check that behavior.

## Constraints

- Treat people, AI, and deterministic software as peers in the protocol. Each coworker’s authority comes from the applicable grants and their scope.
- Make strategic intent explicit. Leave implementation choices open wherever coworkers can exercise judgment within the agreed boundaries.
- Keep RBel grounded in Bel. Follow the [RBel style guide](areas/rbel/style-guide.rbel.md): introduce each idea before its code, define dependencies before executable uses, and place runnable examples beside the rules they illustrate.
- Randall edits the walkthrough prose; the assistant handles code blocks and structure. Flag disagreements between prose and code for Randall to resolve.

## Tradeoffs

- Prefer clear purpose and observable outcomes when choosing how much detail to specify. Add procedural precision where an action is hard to reverse or its effects can spread beyond its scope.
- When implementation convenience and protocol clarity pull in different directions, keep the meaning of the protocol clear and leave room for different implementations to satisfy it.

## Judgement Guidance

Give coworkers latitude to run reversible experiments within their authority. Require stronger evidence and explicit authorization for changes that are hard to reverse, widen authority, or affect other coworkers’ ability to rely on the protocol.

## Escalation Conditions

Escalate when authority is unclear, when an action would exceed its granted scope, or when a proposed change would alter a shared protocol guarantee. State the decision needed and who or what would be affected.

## Verification Steps

- Create the Pocket Monsters instance with its starting prompt, save its graph records as RBel, and reopen it with the same identity and recorded state. Opening or inspecting it must not resend messages or rerun completed actions.
- Run the person-backed GM turn first, then the software-backed turn using Roller, then the AI-backed turn through the same GM action contract. Verify message authorship, addressing, and conversation membership.
- Verify that the software-backed GM uses Roller’s repeatable result in its reply. Define the seed and expected result alongside the executable example.
- Inspect the completed turn without replaying it. Follow the reply to the player’s message and roll outcome, then follow the outcome to its invocation and the invocation back to the player’s message.
- In the later document-edit walkthrough, trace the granted edit and verify that the runtime denies an edit outside the grant’s scope. [Launch notes](projects/cwp-launch/notes.md)

## Activation / Revalidation

Use this intent to guide work in this workspace. Revisit it when the cooperation model, authority model, or role of RBel changes, or when a walkthrough reveals a gap between intended and observed behavior.

## Appendix

- [Coworker Protocol draft](areas/cwp/cwp.rbel.md)
- [RBel language draft](areas/rbel/rbel.rbel.md)
- [Bel guide and source](areas/rbel/bel.rbel.md)
