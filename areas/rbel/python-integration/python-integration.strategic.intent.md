# RBel in Python: strategic Intent

## Purpose

Make the RBel VM embeddable so host applications can run RBel programs and supply general external services, beginning with Rust and Python.

## Boundary

RBel provides execution and a host capability mechanism for services such as HTTP, files, and processes. Hosts control their implementations. The Coworker Protocol ([[CWP]]) defines cooperation contracts; the Coworker Runtime ([[CWR]]) implements them and owns model adapters. Python applications use the CWR interface for model operations, while CWR executes adapter and workflow code through RBel. See the [model operations proposal](../../cwp/memos/model-operations-proposal.md).

The experimental Python CWR interface runs the OpenResponses and OpenRouter Decisions adapters through the RBel Wasm host. The current interface is an adapter and workflow embedding, not a complete CWP runtime: grants, invocation records, streaming and cancellation are not yet implemented. The standalone Rust host exercises the same adapters through HTTP.

## End state

Hosts can run multiple RBel programs with explicit bindings, receive results and errors, and restrict services. Host capabilities support asynchronous completion across Rust, Python, and TypeScript; immediately completed operations remain usable. TypeScript runs in Node and Cloudflare Workers. A TypeScript writing reviewer will use CWR after that boundary is proven.

## Async host direction

Test RBel's existing continuation and scheduling mechanisms first. Prove that an RBel host call can return control to the host and later resume with a result or error in both Node and Cloudflare Workers before choosing the Wasm mechanism. Then apply a compatible contract to Rust and Python. Complete responses are the first target; streaming remains follow-up work.

Existing file and process streams have stateful operations. Their migration scope is undecided: use the prototype and a representative stream operation to assess the work before deciding. Do not assume that a Worker can provide native subprocesses.

## Verification

Exercise async completion and failures across hosts, run multiple programs, and verify Node and Workers behavior. The later reviewer should preserve original classifications and corrections. Revisit the boundary when runtime capabilities or CWP contracts change.
