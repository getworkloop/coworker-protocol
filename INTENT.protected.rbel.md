# coworkerprotocol.org intent

## Purpose

Make coworkerprotocol.org a place where people can understand, run, and build on Coworker Protocol (CWP). Bring the protocol, the RBel language, and working examples together so readers can follow an idea into executable behavior and verify its result.

The [Coworker Protocol intent](areas/cwp/INTENT.protected.rbel.md) governs how coworkers cooperate. This intent guides the work that makes the protocol accessible and usable through this project.

## Current State

The workspace contains the RBel evaluator, Coworker Runtime (CWR), and adapters for agent execution. The Motherboard workflow through RBel CWR needs durable storage and end-to-end verification.

A saved Motherboard exchange supplies a ParentSquare question, Gmail search and read results, and an answer for the first acceptance case.

## End State

TeamWorkloop can run a launch in one live CWR conversation. Three people and their three assistants participate from six machines. Work continues while the laptops are closed, and everyone can catch up on the decisions that need them.

Motherboard works with one real AI coworker running through RBel CWR. A person asks “What is the latest email from ParentSquare?” The coworker searches and reads saved Gmail results, then answers in the same Motherboard conversation with a link to the question.

Motherboard’s conversation, coworker identities, requests, invocations, tool results, and replies survive a runtime restart. The reopened conversation retains its authorship and reply links and can continue with the same coworker.

## Constraints

- Store the Motherboard workflow’s records durably. Reopening stored state must preserve identities and must not rerun completed work.
- Keep changes focused on the TeamWorkloop and Motherboard acceptance cases.
- Use saved Gmail results for the Motherboard milestone.
- Treat people, AI, and deterministic software as peers in the protocol. Each coworker’s authority comes from the applicable grants and their scope.
- Make strategic intent explicit. Leave implementation choices open wherever coworkers can exercise judgment within the agreed boundaries.
- Keep RBel grounded in Bel. Follow the [RBel style guide](areas/rbel/style-guide.rbel.md): introduce each idea before its code, define dependencies before executable uses, and place runnable examples beside the rules they illustrate.
- Randall edits the walkthrough prose; the assistant handles code blocks and structure. Flag disagreements between prose and code for Randall to resolve.

## Judgement Guidance

For TeamWorkloop, start with two RBel processes sharing a durable log and verify that observation continues across restarts.

For Motherboard, choose the smallest complete path that lets the coworker receive the question, use tools, and answer in Motherboard. Reuse runtime and adapter behavior where it serves that path.

Use the [Motherboard project intent](projects/motherboard/INTENT.md) for the acceptance outcome. Keep implementation choices open within the constraints.

## Escalation Conditions

Escalate when authority is unclear, when an action would exceed its granted scope, or when a proposed change would alter a shared protocol guarantee. State the decision needed and who or what would be affected.

## Verification Steps

Follow the [TeamWorkloop project intent](projects/teamworkloop/INTENT.md) for the log, recovery and six-coworker launch checks.

### Motherboard

- Submit the ParentSquare question through Motherboard and run a real AI coworker through RBel CWR.
- Verify that the coworker requests search and read operations and receives the saved Gmail results through the runtime’s tool path.
- Verify that its answer reflects the returned email and appears in the same Motherboard conversation with the correct coworker author and source-message link.
- Inspect the request, tool calls, results, and reply without rerunning completed work.
- Stop and restart the runtime after completing the exchange. Reopen the same conversation and verify that its records, identities, and reply links are intact, with no repeated tool calls or replies.
- Send a follow-up after reopening and verify that the coworker can use the stored conversation context.

## Activation / Revalidation

This intent is active for work in this workspace. The next CWR milestone is TeamWorkloop’s shared conversation. Motherboard remains the acceptance case for tool use. Revalidate after the acceptance case passes or when evidence changes the required outcome.

## Appendix

- [Motherboard milestone intent](projects/motherboard/INTENT.md)
- [Coworker Runtime intent](areas/cwr/INTENT.protected.rbel.md)
- [Coworker Protocol intent](areas/cwp/INTENT.protected.rbel.md)
- [Coworker Protocol draft](areas/cwp/cwp.rbel.md)
- [RBel intent](areas/rbel/INTENT.protected.rbel.md)
- [RBel language draft](areas/rbel/rbel.rbel.md)
- [Bel guide and source](areas/rbel/bel.rbel.md)
