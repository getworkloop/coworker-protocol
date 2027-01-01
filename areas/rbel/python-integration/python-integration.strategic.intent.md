# RBel in Python: strategic Intent

## Purpose

Make the RBel VM embeddable so host applications can run RBel programs and supply general external services, beginning with Rust and Python.

## Desired outcome

Hosts can run multiple RBel programs with explicit bindings, receive results and errors, and restrict services. Host capabilities support asynchronous completion across Rust, Python, and TypeScript; immediately completed operations remain usable. TypeScript runs in Node and Cloudflare Workers.

## Context

The experimental Python CWR interface runs the OpenResponses and OpenRouter Decisions adapters through the RBel Wasm host. The current interface is an adapter and workflow embedding, not a complete CWP runtime: grants, invocation records, streaming and cancellation are not yet implemented. The standalone Rust host exercises the same adapters through HTTP.

## Constraints

RBel provides execution and a host capability mechanism for services such as HTTP, files, and processes. Hosts control their implementations. The Coworker Protocol ([[CWP]]) defines cooperation contracts; the Coworker Runtime ([[CWR]]) implements them and owns model adapters. Python applications use the CWR interface for model operations, while CWR executes adapter and workflow code through RBel. See the [model operations proposal](../../cwp/memos/model-operations-proposal.md).

### Async host direction

Test RBel's existing continuation and scheduling mechanisms first. Prove that an RBel host call can return control to the host and later resume with a result or error in both Node and Cloudflare Workers before choosing the Wasm mechanism. Then apply a compatible contract to Rust and Python. Complete responses are the first target; streaming remains follow-up work.

Existing file and process streams have stateful operations. Their migration scope is undecided: use the prototype and a representative stream operation to assess the work before deciding. Do not assume that a Worker can provide native subprocesses.

## Values

When deciding where a new operation belongs, ask what a second host would need. Keep general services reusable across hosts and provider-specific choices in CWR adapters.

## Risk Tolerance

Hosts can offer different services. A missing binding should produce an explicit error so a caller can tell which service was unavailable.

## Escalation Conditions

If a proposal changes guarantees for programs or transfers responsibility for model operations between RBel and CWR, raise the affected contract with Randall under the [RBel](../INTENT.protected.rbel.md#escalation-conditions) and [CWR](../../cwr/INTENT.protected.rbel.md#escalation-conditions) intents. Independent host experiments can continue.

## Measures

Exercise async completion and failures across hosts, run multiple programs, and verify Node and Workers behavior.

## Activation

Use this intent when embedding RBel or exposing host services to it.

## Revalidation

Revisit the boundary when runtime capabilities or CWP contracts change.

## Deactivation

This intent applies across host implementations until replaced or retired.

## Appendix

[Embedding RBel](README.md) · [RBel intent](../INTENT.protected.rbel.md)
