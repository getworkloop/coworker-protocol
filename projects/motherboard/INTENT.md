# Motherboard through RBel CWR intent

## Purpose

Make Motherboard work with one real AI coworker running through RBel CWR. This is the workspace’s highest priority.

## Current State

The workspace has RBel execution, CWR runtime and adapter work, and AI-backed Text Adventuring examples. The complete Motherboard path still needs verification.

The saved conversation at `tmp/testdata/dayna-motherboard-conversation.json`, positions 19–25, records a ParentSquare question, Gmail search and read calls, their results, and Motherboard’s answer. It supplies the first acceptance case.

## End State

One real AI coworker runs through RBel CWR and answers “What is the latest email from ParentSquare?” in Motherboard. It requests Gmail search and read operations against saved results, then returns an answer in the same conversation linked to the incoming message.

## Constraints

- Apply the parent workspace intent and the CWP, CWR, and RBel intents.
- Use a real AI coworker for acceptance. Saved Gmail results supply tool responses; the coworker chooses the calls and produces the answer.
- Keep shared runtime behavior in RBel. Host adapters connect Motherboard, the AI executor, and the saved Gmail results.
- Preserve coworker authorship, conversation membership, applicable authority, and reply links.
- Historical records are evidence and test data. Reading them must not replay completed actions. Live Gmail is deferred.

## Tradeoffs

Prioritize this complete path over additional coworkers, live services, general infrastructure, and other demonstrations. Reuse existing implementation where it helps this case.

## Judgement Guidance

Follow the incoming question through runtime execution, tool requests and results, and the visible Motherboard reply. Fix gaps that prevent this path from working. Leave implementation tactics open within these constraints.

## Escalation Conditions

Raise changes to the acceptance outcome, authority boundaries, or guarantees other coworkers rely on with Randall. Seek additional authority when the work requires it.

## Verification Steps

- Submit the ParentSquare question through Motherboard and run a real AI coworker through RBel CWR.
- Verify that the coworker requests search and read operations and receives the saved Gmail results through the runtime’s tool path.
- Verify that its answer reflects the returned email and appears in the same Motherboard conversation with the correct coworker author and source-message link.
- Inspect the request, tool calls, results, and reply without rerunning completed work. A stored historical reply or a scripted answer does not establish the real AI acceptance case.

## Activation / Revalidation

Use this intent for the first Motherboard milestone. Revalidate after the case passes, before introducing live Gmail, or if evidence changes the required outcome.

## Appendix

- [Parent workspace intent](../../INTENT.md)
- [CWR intent](../../areas/cwr/INTENT.md)
- [CWP intent](../../areas/cwp/INTENT.md)
- [RBel intent](../../areas/rbel/INTENT.md)
- Local saved Motherboard conversation: `tmp/testdata/dayna-motherboard-conversation.json` at the workspace root; customer data is not committed.
