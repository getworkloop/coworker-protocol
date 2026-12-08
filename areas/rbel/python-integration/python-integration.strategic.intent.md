# RBel in Python: strategic Intent

## Purpose

Make the RBel VM embeddable so host applications can run RBel programs and supply general external services, beginning with Rust and Python.

## Boundary

RBel provides execution and a host capability mechanism for services such as HTTP, files, and processes. Hosts control their implementations. The Coworker Protocol ([[CWP]]) defines cooperation contracts; the Coworker Runtime ([[CWR]]) implements them and owns model adapters. Python applications use the CWR interface for model operations, while CWR executes adapter and workflow code through RBel. See the [model operations proposal](../../cwp/memos/model-operations-proposal.md).

The experimental Python CWR interface runs the OpenResponses and OpenRouter Decisions adapters through the RBel Wasm host. The current interface is an adapter and workflow embedding, not a complete CWP runtime: grants, invocation records, streaming and cancellation are not yet implemented. The standalone Rust host exercises the same adapters through HTTP.

## End state

Hosts can run multiple RBel programs with explicit bindings, receive results and errors, and restrict services. The writing reviewer embeds CWR, runs its assessment, and retains original classifications and human corrections separately. Rust and Python are the first hosts; JavaScript follows.

## Verification

Exercise callbacks and failures, run multiple programs, call the model adapters, and verify review persistence. Revisit the boundary when runtime capabilities or CWP contracts change.
