# RBel in Python: tactical Intent

## Purpose

Provide a reusable Python host for the RBel VM and use it to embed the Coworker Runtime ([[CWR]]).

## Current state

Rust and Python/Wasm hosts bind general named callbacks. The experimental Python CWR interface runs OpenResponses and OpenRouter Decisions adapters using host HTTP. Simulated and live calls exercise the path.

This is not yet a complete Coworker Protocol ([[CWP]]) runtime embedding: the proposed [model-operation boundary](../../cwp/memos/model-operations-proposal.md) does not implement grants, invocation records, streaming, or cancellation. The ABI remains experimental.

## Verification

- Test callback success, missing bindings, and host errors.
- Exercise the Python CWR interface and both adapters, including real model calls.
- Verify the standalone Rust host against each adapter.
- Record runtime and provider limitations.
