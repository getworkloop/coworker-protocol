# The Coworker Protocol intent

## Purpose

Let people, AI, and deterministic software work together as coworkers. Give each coworker a common way to understand why work matters, receive and delegate authority, act within that authority, and verify what happened.

## Desired outcome

A coworker can receive a request, understand its purpose and the limits of its authority, choose how to carry it out, and return a result another coworker can inspect. The record connects that result to the participant, request, and authority under which the work happened.

People, AI, and software can perform the same action through a shared contract that defines its required inputs and results. Changing how a coworker performs an action preserves its identity and the meaning of that contract. Different hosts can implement the protocol while preserving these meanings.

## Context

The CWP draft defines the cooperation model and introduces resources and references. Core definitions remain incomplete. The [Motherboard workflow](../../projects/motherboard/INTENT.md) needs a request, AI execution, Gmail tool calls and results, and a reply that readers can trace back to the request.

## Constraints

- Treat people, AI, and deterministic software as peers. A coworker’s authority comes from applicable grants and their scope, rather than the kind of coworker it is.
- Make the purpose of work and the boundaries of authority explicit. Leave room for coworkers to choose and adapt their approach within those boundaries.
- Distinguish a request from permission to carry it out. Check authority before work produces effects outside its permitted scope.
- Keep requests, actions, results, and their relationships identifiable so coworkers can verify completed work without repeating it.
- Explain protocol rules alongside executable RBel definitions and examples. Use consistent names so readers can follow the same participant, request, grant, and result through each example.

## Values

Use the Motherboard workflow to judge a proposed rule. Ask whether the coworker can understand the request, determine its authority, call the tools, and return an inspectable answer. Define the rules needed for those interactions.

Preserve the meanings of identity, authority, and results while allowing hosts to choose how they execute and store work.

### Booking a meeting through Chief

Randall tells Chief, “Book 30 minutes with Dan and Alice next week.” The message explains why Chief acts now. Chief’s existing invocation grant authorizes booking on Randall’s calendar within its scope. Chief can act directly without issuing a grant for each message.

If Chief asks another coworker to help, that coworker can use its own applicable grants. If the helper needs new authority, Chief needs a [delegation grant](./text-adventuring/scratchpad.rbel.md#L100) that permits issuing it. Chief can narrow the grant to this meeting and must stay within the delegation limits.

When Randall reviews the booking, show the triggering message, the authority Chief used, and the result. Check Randall’s read permissions for each underlying calendar exchange. A link to the booking alone gives no additional access.

### Walkthrough — Who books the meeting?

Start with the [offline delegation example](../cwr/scenarios/office/delegation.rbel.md).
In two fresh runs, Scheduler uses its own availability grants to find the
same opening for Dan and Alice. Randall chooses who books it. Then let
readers make the same choice in [Chief’s live chat](../cwr/scenarios/office/chief-chat.rbel.md)
with simulated calendars.

- **“Book it.”** Chief uses its own booking grant. Scheduler only recommends a time.
- **“Have Scheduler book it.”** Chief needs separate authority to issue
  Scheduler a grant. For this example, the grant covers one booking on
  Randall’s calendar for the agreed guests, start time and duration.
  Scheduler books under its own new grant. It cannot pass that authority on.

Check that CWR denies issuance without delegation authority and prevents
a changed booking, a second booking or onward delegation. When Randall
asks Scheduler to book and permission is missing, explain the denial
without silently switching to Chief.

Let readers trace each outcome to Randall’s instruction, the coworker
who acted and the grant used. For Scheduler’s booking, include the grant
Chief issued and the authority to issue it. Respect each reader’s access
to the underlying records. Reviewing the trace must never repeat the work.

## Risk Tolerance

Try alternative ways to carry out a request in a simulation. Once another coworker relies on the result, preserve the actor, authority and meaning of the recorded action across implementations.

## Escalation Conditions

Raise proposed changes to coworker identity, the meaning of authority, or guarantees that other coworkers or hosts depend on with Randall. Identify the affected behavior and the decision needed. Seek authority from whoever can grant it when a requested action exceeds the current grant.

## Measures

- Complete the [Motherboard acceptance case](../../projects/motherboard/INTENT.md) through RBel CWR with a real AI coworker and saved Gmail results.
- Follow the answer to its question, invocation, selected executor, tool calls, results, and applicable authority.
- Inspect completed records again and verify that the actions do not repeat.
- Verify that requests outside the applicable authority are rejected before dispatch.

## Activation

Use this intent when defining CWP resources, actions, authority, and the behavior hosts must preserve.

## Revalidation

Revisit this intent when an example exposes an ambiguity or when coworkers cannot cooperate through the existing rules.

## Deactivation

This intent applies until it is replaced or retired.

## Appendix

- [Parent coworkerprotocol.org intent](../../INTENT.protected.rbel.md)
- [Coworker Protocol draft](./cwp.rbel.md)
- [Writing style](../../memos/policies/writing-style.md)
- [RBel style guide](../rbel/style-guide.rbel.md)
