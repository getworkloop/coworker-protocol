# Verify standalone pack chat intent

## Purpose

Prove that a person can use the actual TeamWorkspace pack in standalone CWR.

## Current State

Pack evaluation and the document-edit fixture are available. The complete terminal conversation still depends on pack loading, the conversation turn, and both adapters.

## End State

A real agent completes two turns through the terminal. Its second reply uses context from the first turn. The recorded authors and reply links match the exchange.

## Constraints

Start from TeamWorkspace’s `MAIN.rbel.md` and exercise the same conversation path people will use.

## Tradeoffs

Use deterministic checks for reproducibility and a real agent for the acceptance run.

## Judgement Guidance

Choose a short first message that supplies a detail and a follow-up that depends on it.

## Escalation Conditions

Raise discrepancies that change the acceptance criteria or expose unclear identity or authority.

## Verification Steps

1. Open TeamWorkspace from the terminal and address the Chief of Staff.
2. Send two messages and confirm the real agent’s second reply uses the first turn’s context.
3. Inspect the conversation record for one conversation, the right authors, and each reply’s link to its triggering message.

## Activation / Revalidation

Use this intent when the other three subprojects can run together. Repeat the check when the conversation path or adapter contracts change.

## Appendix

- [Parent intent](../INTENT.md)
- [Load the pack](../load-pack/INTENT.md)
- [Run a conversation turn](../conversation-turn/INTENT.md)
- [Connect the adapters](../connect-adapters/INTENT.md)
