# coworkerprotocol.org intent

## Purpose

Make Motherboard work with one real AI coworker running through RBel Coworker Runtime (CWR). This is the highest priority in this workspace.

Coworker Protocol (CWP), RBel, and their executable examples support people, AI, and software working together. The [Coworker Protocol intent](areas/cwp/INTENT.md) governs their cooperation.

## Current State

The workspace contains the RBel evaluator, CWR runtime and adapter work, and runnable Text Adventuring examples. These provide implementation material; the Motherboard acceptance case has not yet been verified through RBel CWR.

The saved Motherboard conversation at `tmp/testdata/dayna-motherboard-conversation.json` (local customer data, not committed) contains the ParentSquare request, Gmail search and read results, and reply at positions 19–25. These historical records supply test data; inspecting them does not execute the new path.

## End State

One real AI coworker runs through RBel CWR and answers “What is the latest email from ParentSquare?” in Motherboard. It requests Gmail search and read operations against saved results, then returns an answer in the same conversation linked to the incoming message.

This is the first acceptance milestone. Live Gmail comes later. The broader goal remains a protocol and language that people can understand, run, and build on.

## Constraints

- Treat people, AI, and deterministic software as peers in the protocol. Each coworker’s authority comes from the applicable grants and their scope.
- Make strategic intent explicit. Leave implementation choices open wherever coworkers can exercise judgment within the agreed boundaries.
- Keep RBel grounded in Bel. Follow the [RBel style guide](areas/rbel/style-guide.rbel.md): introduce each idea before its code, define dependencies before executable uses, and place runnable examples beside the rules they illustrate.
- Randall edits the walkthrough prose; the assistant handles code blocks and structure. Flag disagreements between prose and code for Randall to resolve.

## Tradeoffs

Only undertake work needed to make the Motherboard acceptance case pass. Defer Text Adventuring expansion, standalone TeamWorkspace terminal chat, broader protocol completeness, and unrelated RBel improvements.

Prefer the smallest complete path that preserves coworker identity, applicable authority, and inspectable results.

## Judgement Guidance

Use the [Motherboard project intent](projects/motherboard/INTENT.md) to judge implementation choices. Reuse existing runtime and adapters where they serve the case. Use saved Gmail results for repeatability and a real AI coworker for acceptance.

Choose tactics within existing authority. Raise changes that would affect guarantees other coworkers rely on.

## Escalation Conditions

Escalate when authority is unclear, when an action would exceed its granted scope, or when a proposed change would alter a shared protocol guarantee. State the decision needed and who or what would be affected.

## Verification Steps

- Submit the ParentSquare question through Motherboard and run a real AI coworker through RBel CWR.
- Verify that the coworker requests search and read operations and receives the saved Gmail results through the runtime’s tool path.
- Verify that its answer reflects the returned email and appears in the same Motherboard conversation with the correct coworker author and source-message link.
- Inspect the request, tool calls, results, and reply without rerunning completed work. A stored historical reply or a scripted answer does not establish the real AI acceptance case.

## Activation / Revalidation

Use this intent to guide all work in this workspace. The Motherboard milestone takes precedence over earlier project priorities. Revisit priorities after this case passes or when evidence changes what is needed to make Motherboard work.

## Appendix

- [Motherboard milestone intent](projects/motherboard/INTENT.md)
- [Coworker Runtime intent](areas/cwr/INTENT.md)

- [Coworker Protocol intent](areas/cwp/INTENT.md)
- [Text Adventuring intent](areas/cwp/text-adventuring/INTENT.md)
- [Coworker Protocol draft](areas/cwp/cwp.rbel.md)
- [RBel intent](areas/rbel/INTENT.md)
- [RBel language draft](areas/rbel/rbel.rbel.md)
- [Bel guide and source](areas/rbel/bel.rbel.md)
