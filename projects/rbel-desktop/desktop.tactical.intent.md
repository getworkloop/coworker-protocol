# Connect Workloop Desktop to RBel CWR

## Purpose

For [milestone 4](INTENT.md), let a person use the existing Desktop conversation view with an RBel-backed workspace. Implement this in `wlp-mono` using the [CWR TypeScript integration](cwr.tactical.intent.md) directly from this repository.

## End State

Opening the workspace creates a runtime and loads Hello Assistant. Desktop maps the existing GraphQL queries, mutations and subscriptions to that runtime. The frontend continues to use the same contract. Closing the workspace releases subscriptions, the evaluator and any Codex child.

## Verification

1. Open the scenario's conversation in Desktop. Confirm there is one conversation and Codex has yet to launch.
2. Run the [two-message check](INTENT.md) through the composer. Observe both replies without refreshing. Compare the UI and GraphQL records with CWR for order, authorship, reply links and duplicates.
3. Open another workspace and verify the first conversation is absent. Close the first workspace while a read is pending and verify cleanup without disrupting the second. A reopened in-memory workspace starts fresh.
