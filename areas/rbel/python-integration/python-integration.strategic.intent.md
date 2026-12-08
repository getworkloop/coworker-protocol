# RBel in Python: strategic Intent

**Architecture direction:** RBel embedding exposes general host services such as I/O, HTTP, and process access. CWR embedding owns model-facing operations and provider integrations, including OpenResponses and OpenRouter Decisions. CWR adapters may use RBel host I/O. The current prototype binds `openrouter.decisions` directly as an RBel capability; that is an implementation to move into CWR, not the intended language-level contract. The current-state descriptions below describe the prototype; earlier plans that place model operations in the RBel host are superseded.

## Purpose

Make RBel easy to embed in host languages that provide services such as model access and HTTP, starting with Rust, then Python and the active-voice reviewer.

## End State

Host applications can run different RBel programs and use their results. The first milestone proves a Rust host and then a Python host; JavaScript is the next planned host. RBel owns assessment logic and model instructions; Python supplies model access and manages credentials. The reviewer exercises this integration on a real document, including Luna clause identification, Jev classification, and human corrections.

## Parent intents

- [RBel Intent](../INTENT.md): make purpose, execution, and verification available together.
- [Writing graders Intent](../../../projects/writing-graders/writing-graders.strategic.intent.md): provide an inspectable writing assessment.

## Current State

The review app runs RBel assessment logic through a Python Wasm host; the host provides HTTP and OpenRouter Decisions. The Rust host also supports these capabilities, and both were exercised with live model calls. The Wasm bridge and host API are experimental; child processes remain unavailable on WASI. Streaming and JavaScript hosting remain future work.

## Scope and constraints

- After proving the Rust boundary, explore an in-process Wasm host for Python; use a native subprocess fallback if required capabilities cannot yet work in Wasm.
- Support different RBel programs and expose only host capabilities needed for initial uses.
- Python provides model access and manages credentials; RBel owns assessment logic and prompts.
- Preserve source-linked classifications, model identity, and separate reviewer corrections.
- Preserve RBel language and document execution semantics.

## VM and host boundary

Retain the RBel VM and runtime, currently implemented in Rust, for evaluation and execution. Host services supply I/O, HTTP, model calls, and other external operations. The standalone CLI may use Rust host services; an embedded application may provide services in Python, JavaScript, or another host language. RBel already reaches operating-system I/O through Rust host code. Investigate and reuse the existing bridges where appropriate before introducing a separate mechanism. This is a direction to validate, not a claim that all services are already replaceable.

## Host capability direction

- RBel programs request named capabilities; each host binds those names to its own functions and controls what is available. The first uses are host-provided HTTP for an RBel OpenResponses adapter and the separate openrouter.decisions capability.
- Missing requested bindings produce an understandable error and stop the affected run.
- The first interface returns complete responses. Streaming is an important follow-up for broader usefulness; its cost and design remain unmeasured. Async execution and streaming are separate questions.
- Aim for the same RBel-facing capability contract across Wasm and native fallback, and design it so another host language can implement it. Rust and Python are the first milestone; JavaScript follows.
- Reassess the RBel host boundary so hosts can supply services such as HTTP rather than requiring RBel to implement those stacks.
- Establish the boundary with a Rust host first: verify a test callback, an OpenResponses model request through host HTTP, and a separate real openrouter.decisions/Jev request, replacing the RBel experiment's curl subprocess. Then expose the same RBel-facing capability through Wasm to Python and the reviewer. JavaScript is the next planned host.

## Adapters and capabilities

RBel adapters speak protocols; hosts provide the services and resources they use, including connection and authorization. The [adapters and capabilities inventory](memos/adapters-and-capabilities.md) records the OpenResponses and Codex adapters, the HTTP and openrouter.decisions capabilities, and existing file and process I/O. The host may be an application, service, CLI, or embedding; it is not defined by a programming language.

## Judgment guidance

Use the reviewer to establish that the boundary is useful. Leave the concrete Python API, Wasm interfaces, host capabilities, and fallback mechanics to implementation. The Rust sample HTTP implementation is scoped to the OpenRouter Responses endpoint; broader HTTP and streaming behavior remain design work.

## Verification

Run two distinct RBel programs through Python. Exercise the reviewer on a real document through Luna and Jev, inspect classifications, save a correction, and reopen it with both original and correction intact. Demonstrate useful errors for execution and capability failures. Record the runtime path and any Wasm limitations.

## Revalidation

Revisit when runtime capabilities, reviewer needs, or supported integration needs change.
