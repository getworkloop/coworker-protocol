# Coworker Protocol workspace intent

## Purpose

Build the Coworker Protocol (CWP) so people, AI, and deterministic software can work together as coworkers. Give them a common way to understand the purpose of work, delegate and receive authority, use judgment within that authority, and verify what happened.

## First Priority

Make [Stuck Door](areas/cwp/stuck-door/MAIN.rbel.md), the Dungeons & Dragons–style example, the first CWP milestone. A player tries to open a stuck door, the game master calls Roller, and Roller returns a fixed roll of 4. The player gets a reply in the same conversation and can inspect the records that connect it to their message and the roll.

Use the scripted game master for the repeatable proof. Then exercise the same action contract with the Codex-powered game master. [Proof notes](areas/cwp/stuck-door/sketch-notes.rbel.md) · [Runtime examples](areas/cwp/stuck-door/scratchpad.rbel.md)

## Current State

- The CWP draft explains the cooperation model, introduces resource addressing, and outlines the core protocol definitions. Several of those definitions are still stubs.
- The RBel draft describes the literate language conventions and includes an executable document scanner with verification examples. The workspace also contains the Bel guide and source it builds on.
- The Stuck Door pack has a scripted turn and runtime examples for posting the player’s message, dispatching the roll, and linking the game master’s reply to both. The Codex game master integration is still planned.

## End State

People, AI, and software can collaborate through the same protocol. A coworker can receive a request, understand the intent and scope of its authority, choose an approach within that scope, and produce an outcome that others can verify. Another coworker can trace that outcome to the actor, the request, and the authority under which the action was taken.

RBel gives coworkers a shared source for the reasoning behind protocol definitions, their executable behavior, and examples that check that behavior.

## Constraints

- Treat people, AI, and deterministic software as peers in the protocol. Each coworker’s authority comes from the applicable grants and their scope.
- Make strategic intent explicit. Leave implementation choices open wherever coworkers can exercise judgment within the agreed boundaries.
- Keep RBel grounded in Bel. Keep the prose, executable definitions, and verification examples together where they describe the same behavior.

## Tradeoffs

- Prefer clear purpose and observable outcomes when choosing how much detail to specify. Add procedural precision where an action is hard to reverse or its effects can spread beyond its scope.
- When implementation convenience and protocol clarity pull in different directions, keep the meaning of the protocol clear and leave room for different implementations to satisfy it.

## Judgement Guidance

Give coworkers latitude to run reversible experiments within their authority. Require stronger evidence and explicit authorization for changes that are hard to reverse, widen authority, or affect other coworkers’ ability to rely on the protocol.

## Escalation Conditions

Escalate when authority is unclear, when an action would exceed its granted scope, or when a proposed change would alter a shared protocol guarantee. State the decision needed and who or what would be affected.

## Verification Steps

- Run the Stuck Door turn and confirm that Roller returns 4 and the game master narrates the door opening in the same conversation.
- Inspect the completed turn without replaying it. Follow the reply to the player’s message and roll outcome, then follow the outcome to its invocation and the invocation back to the player’s message.
- In the later document-edit walkthrough, trace the granted edit and verify that the runtime denies an edit outside the grant’s scope. [Launch notes](projects/cwp-launch/notes.md)

## Activation / Revalidation

Use this intent to guide work in this workspace. Revisit it when the cooperation model, authority model, or role of RBel changes, or when a walkthrough reveals a gap between intended and observed behavior.

## Appendix

- [Coworker Protocol draft](areas/cwp/cwp.rbel.md)
- [RBel language draft](areas/rbel/rbel.rbel.md)
- [Bel guide and source](areas/rbel/bel.rbel.md)
