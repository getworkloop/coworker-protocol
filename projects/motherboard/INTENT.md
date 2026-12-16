# Motherboard through RBel CWR intent

## Purpose

Make Motherboard work with one real AI coworker running through RBel CWR. This is the workspace’s highest priority.

## Current State

RBel execution, CWR runtime operations, and agent adapters are available. The complete Motherboard path needs durable storage and end-to-end verification.

A saved Motherboard exchange records the ParentSquare question, Gmail search and read calls, their results, and the answer. It supplies the first acceptance case.

## End State

One real AI coworker runs through RBel CWR and answers “What is the latest email from ParentSquare?” in Motherboard. It requests Gmail search and read operations against saved results, then returns an answer in the same conversation linked to the incoming message.

Motherboard’s conversation, coworker identities, requests, invocations, tool results, and replies survive a runtime restart. The reopened conversation retains its authorship and reply links and can continue with the same coworker.

## Constraints

- Store the Motherboard workflow’s records durably. Reopening stored state must preserve identities and must not rerun completed work.
- Apply the parent workspace intent and the CWP, CWR, and RBel intents.
- Use a real AI coworker for acceptance. Saved Gmail results supply tool responses; the coworker chooses the calls and produces the answer.
- Keep shared runtime behavior in RBel. Host adapters connect Motherboard, the AI executor, and the saved Gmail results.
- Preserve coworker authorship, conversation membership, applicable authority, and reply links.
- Historical records are evidence and test data. Reading them must not replay completed actions. Live Gmail is deferred.

## Judgement Guidance

Reuse existing implementation where it helps complete this case.

Follow the incoming question through runtime execution, tool requests and results, and the visible Motherboard reply. Fix gaps that prevent this path from working. Leave implementation tactics open within these constraints.

## Escalation Conditions

Raise changes to the acceptance outcome, authority boundaries, or guarantees other coworkers rely on with Randall. Seek additional authority when the work requires it.

## Verification Steps

- Submit the ParentSquare question through Motherboard and run a real AI coworker through RBel CWR.
- Verify that the coworker requests search and read operations and receives the saved Gmail results through the runtime’s tool path.
- Verify that its answer reflects the returned email and appears in the same Motherboard conversation with the correct coworker author and source-message link.
- Inspect the request, tool calls, results, and reply without rerunning completed work.
- Stop and restart the runtime after completing the exchange. Reopen the same conversation and verify that its records, identities, and reply links are intact, with no repeated tool calls or replies.
- Send a follow-up after reopening and verify that the coworker can use the stored conversation context.

## Activation / Revalidation

This intent is active. Use this intent for the first Motherboard milestone. Revalidate after the case passes, before introducing live Gmail, or if evidence changes the required outcome.

## Appendix

- [Parent workspace intent](../../INTENT.protected.rbel.md)
- [CWR intent](../../areas/cwr/INTENT.protected.rbel.md)
- [CWP intent](../../areas/cwp/INTENT.protected.rbel.md)
- [RBel intent](../../areas/rbel/INTENT.protected.rbel.md)
