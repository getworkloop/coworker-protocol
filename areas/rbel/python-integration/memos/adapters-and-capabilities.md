# CWR adapters and RBel host capabilities

RBel hosts supply general services such as HTTP, process and stream I/O, and file I/O. The host decides which services and resources are available. The Coworker Protocol ([[CWP]]) defines cooperation contracts; the Coworker Runtime ([[CWR]]) implements them and owns model-facing integrations. The [model operations proposal](../../../cwp/memos/model-operations-proposal.md) identifies the contract work still needed.

## CWR adapters

- **OpenResponses:** constructs non-streaming requests and returns responses through host HTTP. Streaming and tool loops are future work.
- **OpenRouter Decisions:** constructs provider-specific decision requests over host HTTP. Jev is a model accessed through that API.
- **Codex app-server:** [speaks its process protocol](../../../cwr/adapters/codex.rbel.md) and currently uses native process and stream I/O.

## Embedding

The Rust host and experimental Python CWR interface execute the model adapters through RBel. The writing reviewer uses the Python interface. The sample HTTP implementations restrict endpoints and provide credentials. CWP grants and invocation records are not yet enforced by this interface; streaming and JavaScript hosting remain future work.
