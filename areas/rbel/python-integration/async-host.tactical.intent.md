# Async RBel host capabilities: tactical Intent

## Purpose

Allow a host to complete RBel capability requests asynchronously so TypeScript applications can use CWR model adapters in Node and Cloudflare Workers. Keep the RBel VM and let CWR own model integrations.

## Desired outcome

A named host capability may complete later with a complete result or error. Rust, Python, and TypeScript hosts support the same RBel-facing behavior; hosts may also complete immediately. A Python or TypeScript application can use CWR model adapters without placing provider-specific model operations in the RBel host interface.

## Context

A model request may outlive the current call into Wasm. Node and Cloudflare Workers expose different host services.

## Constraints

1. Test whether RBel continuations and the scheduler can suspend an RBel host call, return control to its host, and resume with a result or error. Prove the behavior in both Node and Cloudflare Workers. Compare alternatives if the existing control flow cannot provide it.
2. Exercise a representative stateful stream operation and report the additional work and host limitations. Decide whether to migrate existing file and process streams after this evidence; their full migration is not yet agreed.
3. Expose a compatible asynchronous capability contract to Rust, Python, and TypeScript, and verify a complete-response HTTP model request through CWR.

Streaming is a follow-up and is distinct from asynchronous completion. Preserve current functionality while migrating; exact API and suspension mechanism are implementation decisions. Workers do not need to provide a native subprocess capability.

## Values

When suspension mechanisms differ across hosts, favor the one that lets a program handle immediate and delayed results the same way. Leave the choice of yield points to the implementation.

## Risk Tolerance

Prototype with one stateful stream. Vary the timing of completion and cancellation while checking that resuming a call never repeats an external effect.

## Escalation Conditions

Bring the stream experiment and its lifetime and cancellation costs to the owner of the [integration intent](python-integration.strategic.intent.md) before expanding the migration to existing streams. Work on complete responses can continue.

## Measures

- In Node and Workers, demonstrate delayed completion, immediate completion, missing bindings, and host errors without repeating a call.
- Demonstrate one stateful stream operation and document lifetime, cancellation, and host availability implications before deciding migration scope.
- Exercise equivalent capability behavior through Rust and Python, then a CWR model call.
- Record actual runtime limitations and the chosen Wasm mechanism.

## Activation

Use this intent for asynchronous completion of host capabilities.

## Revalidation

Recheck the design when a host cannot suspend and resume safely or the stream experiment exposes a lifetime issue.

## Deactivation

Finish this work when the complete-response path passes across hosts and the stream findings are recorded.

## Appendix

### Parent intents

- [RBel integration strategic Intent](python-integration.strategic.intent.md)
- [RBel Intent](../INTENT.protected.rbel.md)
