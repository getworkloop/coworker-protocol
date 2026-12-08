# RBel adapters and host capabilities

**Architecture direction:** RBel embedding exposes general host services such as I/O, HTTP, and process access. CWR embedding owns model-facing operations and provider integrations, including OpenResponses and OpenRouter Decisions. CWR adapters may use RBel host I/O. The current prototype binds `openrouter.decisions` directly as an RBel capability; that is an implementation to move into CWR, not the intended language-level contract. The current-state descriptions below describe the prototype; earlier plans that place model operations in the RBel host are superseded.

This inventory records the agreed direction. Capability names and detailed request and response shapes remain design work except for the agreed name openrouter.decisions. The first complete-response implementation is experimental.

## How they fit

The RBel runtime and VM execute programs. RBel adapters speak external protocols and own their protocol-level behavior. A host is the environment running RBel: an app, service, CLI, or embedding. It binds capabilities to implementations, decides which are available, and supplies connection configuration, authorization, and resources. Programs request named capabilities; missing bindings fail clearly.

The standalone CLI can use Rust host services. An embedded app can supply services from Python or another environment. Aim for the same RBel-facing contract in Wasm and the native fallback. Explore the existing Rust bridges before adding parallel mechanisms.

## RBel adapters

- OpenResponses: initial non-streaming implementation. Construct and interpret OpenResponses protocol requests, response items, and errors. Start with a complete non-streaming response and leave incremental semantic events for the streaming follow-up. Use host HTTP and configuration/authorization. See https://www.openresponses.org/specification.
- Codex app-server: exists in [codex.rbel.md](../../../cwr/adapters/codex.rbel.md). It speaks the app-server protocol, manages process and thread state, and translates requests and events. It currently uses native child-process and stream I/O; how it uses the host boundary remains to be designed.

## Host capabilities

- HTTP: initial host service for requests made by protocol adapters. The example Rust host supports the OpenRouter Responses endpoint, while the Python reviewer binds that endpoint; broader HTTP, credential, and request contracts remain open.
- openrouter.decisions: agreed name for the separate OpenRouter Decisions capability. RBel provides a request including model, state, and questions; the host handles the connection and authorization and returns the result. Jev is a model used through this API. Detailed shapes and error mapping remain open. Do not represent this as an OpenResponses API.
- Process and stream I/O: exists on native hosts and is used by Codex; child processes are unavailable on WASI. Future capability contracts, stateful lifetimes, and host availability need design.
- File I/O: exists through Rust streams and WASI host-granted access. The future capability contract and stateful stream behavior need design.

## Delivery and verification

First establish the host boundary in Rust with callbacks and clear missing-binding and host-error behavior. Verify a real non-streaming OpenResponses model request through host HTTP, and a separate real openrouter.decisions Jev request without the RBel curl subprocess. Then expose the same RBel-facing behavior to Python, exploring Wasm first and using a native subprocess fallback if required capabilities are unavailable. Exercise the active-voice reviewer, retain original results and corrections, and test multiple RBel programs. JavaScript is the next planned host.

The existing reviewer uses Luna for clause identification and Jev for classification. Verify that the chosen endpoint and model support OpenResponses before switching the Luna path; do not assume OpenRouter Decisions is an OpenResponses endpoint. Streaming is important for broader usefulness but is a follow-up; async and streaming are separate design questions.
