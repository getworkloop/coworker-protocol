# Run RBel CWR in Workloop Desktop

## Purpose

A person can open a workspace in Workloop Desktop and talk to the Codex assistant defined by [Hello Assistant](../../areas/cwr/scenarios/hello-assistant.rbel.md). The same pack should run unchanged in the RBel REPL and Desktop. Other TypeScript applications should be able to embed RBel or use CWR independently of Desktop.

## Current State

Hello Assistant creates an in-memory graph, opens a session and starts a conversation. It launches Codex on the first message. The [browser REPL](../../site/tools/runtime.ts) can supply source documents, and the [async host experiment](../../experiments/async-host/README.md) can suspend and resume capability calls. We still need to demonstrate both behaviors in one persistent evaluator with working process streams. The [host catalog](hello-assistant-host.md) records the observed gaps and test cases.

## End State

Desktop manages one persistent Wasm evaluator per open RBel workspace through two TypeScript libraries. The RBel library loads documents, exchanges values and connects the evaluator to host capabilities. The CWR library exposes typed conversation operations and asynchronous events. RBel CWR owns the graph, grants, history, dispatch and replies. Desktop's TypeScript GraphQL layer serves the existing frontend.

## Milestones

| Order | Tactical Intent | First observable result |
| --- | --- | --- |
| 1 | [Embed RBel in TypeScript](rbel.tactical.intent.md) | A second call can inspect the conversation created at load time. |
| 2 | [Run the Codex adapter](host.tactical.intent.md) | A real second turn recalls the first, then the child shuts down. |
| 3 | [Expose CWR to TypeScript](cwr.tactical.intent.md) | A TypeScript caller receives both replies with authorship and reply links. |
| 4 | [Connect Desktop](desktop.tactical.intent.md) | The existing conversation view receives both replies through GraphQL. |

## Constraints

- Keep milestones 1–3 in this repository. Implement milestone 4 in `wlp-mono`. Consume the libraries directly from `coworker-protocol` initially. Defer npm publishing.
- Organize host integrations under `areas/rbel/integrations/<language>/` and `areas/cwr/integrations/<language>/`. Use the same convention for TypeScript, Python and Rust. When moving existing integrations, update their callers and tests together.
- Keep conversation state in memory for this milestone. Preserve the existing frontend and GraphQL contract. Persistence, token streaming and parallel Codex turns can wait.

## Judgement Guidance

Start with the real scenario and follow its imports. Keep the TypeScript API and the mechanism for bridging process I/O open until the first working calls establish what each library needs. The [RBel Intent](../../areas/rbel/INTENT.md) and [CWR Intent](../../areas/cwr/INTENT.md) guide their respective implementations.

## Escalation Conditions

Raise changes that would require altering the pack, changing the frontend contract or broadening a coworker's authority.

## Verification Steps

In Desktop, send “Remember the word kestrel.” Then ask “Which word did I ask you to remember?” Confirm the answer, inspect the two message and reply pairs in CWR, and verify each appears once in the UI. Close the workspace and confirm its evaluator and Codex child are gone.
