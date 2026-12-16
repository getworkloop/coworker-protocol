# Async RBel host capabilities: tactical Intent

## Purpose

Allow a host to complete RBel capability requests asynchronously so TypeScript applications can use CWR model adapters in Node and Cloudflare Workers. Keep the RBel VM and let CWR own model integrations.

## Parent intents

- [RBel integration strategic Intent](python-integration.strategic.intent.md)
- [RBel Intent](../INTENT.protected.rbel.md)

## Current state

The Rust and Python/Wasm embeddings bind synchronous callbacks. A continuation spike in Node and local Workers returned a host-owned stream request and resumed after delayed success and failure. The current capability primitive and real file/process streams have not been migrated. Bel provides continuations and cooperative threads; the observables scratchpad describes pending work, not a verified host-async API.

## End state

A named host capability may complete later with a complete result or error. Rust, Python, and TypeScript hosts support the same RBel-facing behavior; hosts may also complete immediately. A Python or TypeScript application can use CWR model adapters without placing provider-specific model operations in the RBel host interface.

## Order and boundaries

1. Test whether RBel continuations and the scheduler can suspend an RBel host call, return control to its host, and resume with a result or error. Prove the behavior in both Node and Cloudflare Workers. Compare alternatives if the existing control flow cannot provide it.
2. Exercise a representative stateful stream operation and report the additional work and host limitations. Decide whether to migrate existing file and process streams after this evidence; their full migration is not yet agreed.
3. Expose a compatible asynchronous capability contract to Rust, Python, and TypeScript, and verify a complete-response HTTP model request through CWR.
4. Use the proven TypeScript embedding to build the writing reviewer for Node and Workers, preserving the existing assessment and correction workflow.

Streaming is a follow-up and is distinct from asynchronous completion. Preserve current functionality while migrating; exact API and suspension mechanism are implementation decisions. Workers do not need to provide a native subprocess capability.

## Verification

- In Node and Workers, demonstrate delayed completion, immediate completion, missing bindings, and host errors without repeating a call.
- Demonstrate one stateful stream operation and document lifetime, cancellation, and host availability implications before deciding migration scope.
- Exercise equivalent capability behavior through Rust and Python, then a CWR model call.
- Run the TypeScript reviewer on both targets, save a correction, and reopen it with the original classification.
- Record actual runtime limitations and the chosen Wasm mechanism.

## Status and revalidation

The initial continuation spike is recorded in [the experiment](../../../experiments/async-host/README.md). The stream migration decision remains open until a real stream primitive is tested. Revalidate when host capabilities, CWP contracts, or supported runtimes change.
