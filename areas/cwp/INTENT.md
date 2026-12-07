# The Coworker Protocol intent

## Purpose

Let people, AI, and deterministic software work together as coworkers. Give each coworker a common way to understand why work matters, receive and delegate authority, act within that authority, and verify what happened.

## Current State

The CWP draft defines the cooperation model and introduces resources and references. Core definitions remain incomplete. The [Motherboard workflow](../../projects/motherboard/INTENT.md) needs a request, AI execution, Gmail tool calls and results, and a reply that readers can trace back to the request.

## End State

A coworker can receive a request, understand its purpose and the limits of its authority, choose how to carry it out, and return a result another coworker can inspect. The record connects that result to the participant, request, and authority under which the work happened.

People, AI, and software can perform the same action through a shared contract that defines its required inputs and results. Changing how a coworker performs an action preserves its identity and the meaning of that contract. Different hosts can implement the protocol while preserving these meanings.

## Constraints

- Treat people, AI, and deterministic software as peers. A coworker’s authority comes from applicable grants and their scope, rather than the kind of coworker it is.
- Make the purpose of work and the boundaries of authority explicit. Leave room for coworkers to choose and adapt their approach within those boundaries.
- Distinguish a request from permission to carry it out. Check authority before work produces effects outside its permitted scope.
- Keep requests, actions, results, and their relationships identifiable so coworkers can verify completed work without repeating it.
- Explain protocol rules alongside executable RBel definitions and examples. Use consistent names so readers can follow the same participant, request, grant, and result through each example.

## Judgement Guidance

Use the Motherboard workflow to judge a proposed rule. Ask whether the coworker can understand the request, determine its authority, call the tools, and return an inspectable answer. Define the rules needed for those interactions.

Preserve the meanings of identity, authority, and results while allowing hosts to choose how they execute and store work.

## Escalation Conditions

Raise proposed changes to coworker identity, the meaning of authority, or guarantees that other coworkers or hosts depend on with Randall. Identify the affected behavior and the decision needed. Seek authority from whoever can grant it when a requested action exceeds the current grant.

## Verification Steps

- Complete the [Motherboard acceptance case](../../projects/motherboard/INTENT.md) through RBel CWR with a real AI coworker and saved Gmail results.
- Follow the answer to its question, invocation, selected executor, tool calls, results, and applicable authority.
- Inspect completed records again and verify that the actions do not repeat.
- Verify that requests outside the applicable authority are rejected before dispatch.

## Activation / Revalidation

This intent is active. Use this intent when defining CWP resources, actions, authority, and the behavior hosts must preserve. Revisit it when an example exposes an ambiguity or when coworkers cannot cooperate through the existing rules.

## Appendix

- [Parent coworkerprotocol.org intent](../../INTENT.md)
- [Coworker Protocol draft](./cwp.rbel.md)
- [Writing style](../../memos/policies/writing-style.md)
- [RBel style guide](../rbel/style-guide.rbel.md)
