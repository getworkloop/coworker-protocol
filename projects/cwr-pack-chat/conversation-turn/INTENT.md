# Run a conversation turn intent

## Purpose

Give CWR one operation for sending a message to a coworker and recording the reply.

## Current State

The protocol draft names messages, conversations, and adapters. The fixture records action outcomes. CWR has no standalone conversation turn yet.

## End State

`cwr.rbel.md` records the incoming message, supplies the relevant conversation context to the coworker adapter, and records its response in the same conversation with the correct author and reply link.

## Constraints

CWR owns message attribution and reply links. Use the sender identity supplied by the session.

## Tradeoffs

Define the minimum message and conversation fields needed to complete and inspect two turns.

## Judgement Guidance

Use a deterministic adapter to verify routing and context independently of agent output.

## Escalation Conditions

Raise ambiguity about which actor can author a message or how a reply is linked.

## Verification Steps

Submit two messages through the same conversation. Verify the adapter sees the first exchange on the second turn and that each returned reply links to its own incoming message.

## Activation / Revalidation

Use this intent when defining the RBel conversation operation. Revisit it if the message or adapter contract changes.

## Appendix

- [Parent intent](../INTENT.md)
- [CWP protocol draft](../../../areas/cwp/cwp.rbel.md)
