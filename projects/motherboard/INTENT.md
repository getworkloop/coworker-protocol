# Motherboard through RBel CWR intent

## Purpose

Make Motherboard work with one real AI coworker running through RBel CWR.

## Desired outcome

One real AI coworker runs through RBel CWR and answers “What is the latest email from ParentSquare?” in Motherboard. It requests Gmail search and read operations against saved results, then returns an answer in the same conversation linked to the incoming message.

Motherboard’s conversation, coworker identities, requests, invocations, tool results, and replies survive a runtime restart. The reopened conversation retains its authorship and reply links and can continue with the same coworker.

## Context

The first milestone uses saved Gmail results so a real coworker can choose its tools without needing access to a live mailbox.

## Constraints

- Store the Motherboard workflow’s records durably. Reopening stored state must preserve identities and must not rerun completed work.
- Apply the parent workspace intent and the CWP, CWR, and RBel intents.
- Use a real AI coworker for acceptance. Saved Gmail results supply tool responses; the coworker chooses the calls and produces the answer.
- Keep shared runtime behavior in RBel. Host adapters connect Motherboard, the AI executor, and the saved Gmail results.
- Preserve coworker authorship, conversation membership, applicable authority, and reply links.
- Historical records are evidence and test data. Reading them must not replay completed actions. Live Gmail is deferred.

## Values

Reuse existing implementation where it helps complete this case.

Follow the incoming question through runtime execution, tool requests and results, and the visible Motherboard reply. Fix gaps that prevent this path from working. Leave implementation tactics open within these constraints.

## Risk Tolerance

Try different ways to answer the question against the saved Gmail results. Reopening the conversation must leave completed actions untouched.

## Escalation Conditions

Raise changes to the acceptance outcome, authority boundaries, or guarantees other coworkers rely on with Randall. Seek additional authority when the work requires it.

## Measures

- Submit the ParentSquare question through Motherboard and run a real AI coworker through RBel CWR.
- Verify that the coworker requests search and read operations and receives the saved Gmail results through the runtime’s tool path.
- Verify that its answer reflects the returned email and appears in the same Motherboard conversation with the correct coworker author and source-message link.
- Inspect the request, tool calls, results, and reply without rerunning completed work.
- Stop and restart the runtime after completing the exchange. Reopen the same conversation and verify that its records, identities, and reply links are intact, with no repeated tool calls or replies.
- Send a follow-up after reopening and verify that the coworker can use the stored conversation context.

## Activation

Use this intent for the first Motherboard milestone.

## Revalidation

Revalidate after the case passes, before introducing live Gmail, or if evidence changes the required outcome.

## Deactivation

This milestone ends when the coworker can answer the question and continue after restart. Live Gmail remains separate work.

## Appendix

- [Parent workspace intent](../../INTENT.protected.rbel.md)
- [CWR intent](../../areas/cwr/INTENT.protected.rbel.md)
- [CWP intent](../../areas/cwp/INTENT.protected.rbel.md)
- [RBel intent](../../areas/rbel/INTENT.protected.rbel.md)
