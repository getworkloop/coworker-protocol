# Coworker Protocol workspace intent

## Purpose

Build the Coworker Protocol (CWP) so people, AI, and deterministic software can work together as coworkers. Give them a common way to understand the purpose of work, delegate and receive authority, use judgment within that authority, and verify what happened.

## Desired outcome

People, AI, and software can collaborate through the same protocol. A coworker can receive a request, understand the intent and scope of its authority, choose an approach within that scope, and produce an outcome that others can verify. Another coworker can trace that outcome to the actor, the request, and the authority under which the action was taken.

RBel gives coworkers a shared source for the reasoning behind protocol definitions, their executable behavior, and examples that check that behavior.

## Context

Coworkers can use different implementations to carry out a shared contract. They need to know which outcomes they can rely on and which choices remain open.

## Constraints

- Treat people, AI, and deterministic software as peers in the protocol. Each coworker’s authority comes from the applicable grants and their scope.
- Make strategic intent explicit. Leave implementation choices open wherever coworkers can exercise judgment within the agreed boundaries.
- Keep RBel grounded in Bel. Keep the prose, executable definitions, and verification examples together where they describe the same behavior.

## Values

- Prefer clear purpose and observable outcomes when choosing how much detail to specify. Add procedural precision where an action is hard to reverse or its effects can spread beyond its scope.
- When implementation convenience and protocol clarity pull in different directions, keep the meaning of the protocol clear and leave room for different implementations to satisfy it.

## Risk Tolerance

Give coworkers latitude to run reversible experiments within their authority. Require stronger evidence for changes that are hard to reverse, widen authority or affect other coworkers’ ability to rely on the protocol.

## Escalation Conditions

When authority is unclear or an action would exceed its scope, ask whoever can grant that authority. Obtain explicit authorization from the responsible owner before making any of the higher-risk changes above. Raise changes to a shared guarantee with its owner. Explain the decision needed and who would be affected. Continue independent work within existing authority.

## Measures

- Walk through one collaboration involving a person, an AI coworker, and a software coworker. Trace the request, delegated authority, action, and outcome.
- Check that an action outside the granted scope is denied and that the denial can be attributed to the relevant authority decision.
- Run the RBel examples for the behavior used in the walkthrough. Check that their results match what the surrounding prose leads a reader to expect.

## Activation

Use this intent to guide work in this workspace.

## Revalidation

Revisit it when the cooperation model, authority model, or role of RBel changes, or when a walkthrough reveals a gap between intended and observed behavior.

## Deactivation

This intent applies until it is replaced or retired.

## Appendix

- [Posts about decisions and discoveries](memos/posts/README.md)
- [Coworker Protocol draft](areas/cwp/cwp.rbel.md)
- [RBel language draft](areas/rbel/rbel.rbel.md)
- [Bel guide and source](areas/rbel/bel.rbel.md)
