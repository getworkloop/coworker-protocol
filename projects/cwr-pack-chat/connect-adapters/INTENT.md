# Connect the adapters intent

## Purpose

Connect a terminal session and the Chief of Staff agent to the same standalone CWR conversation.

## Current State

The pack names a Chief of Staff adapter binding. The terminal session and agent adapter still need implementations. The [Pocket Monsters REPL demo](../../../areas/cwp/text-adventuring/play-pocket-monsters.rbel.md) provides a working example of keeping a Codex thread open across player moves.

## End State

A person can submit a message in the terminal and see the response from a Chief of Staff agent that receives its turn and context from CWR.

## Constraints

The terminal adapter handles session input and display. The coworker adapter handles agent execution. Follow the parent intent for attribution and scope.

## Tradeoffs

Keep the first terminal interaction and agent integration small enough to exercise the complete conversation path.

## Judgement Guidance

Use the [conversation turn operation](../conversation-turn/INTENT.md) as the seam between the adapters. Use a deterministic adapter for repeatable tests.

## Escalation Conditions

Raise any decision requiring additional authority to run the agent or share conversation data.

## Verification Steps

Verify the terminal submits input using the session’s sender identity and displays the CWR reply. Verify the Chief of Staff adapter can respond using the context CWR supplies.

## Activation / Revalidation

Use this intent to connect the two adapters. Revisit it when either adapter contract changes.

## Appendix

- [Parent intent](../INTENT.md)
- [Conversation turn intent](../conversation-turn/INTENT.md)
