# RBel in Python: tactical Intent

## Purpose

Provide a reusable Python host for the RBel VM and use it to embed the Coworker Runtime ([[CWR]]) in the active-voice reviewer.

## Current state

Rust and Python/Wasm hosts bind general named callbacks. The reviewer uses the experimental Python CWR adapter and workflow interface; CWR's OpenResponses and OpenRouter Decisions adapters use host HTTP. Simulated and live assessments exercise the path, and the reviewer retains original classifications and corrections.

This is not yet a complete Coworker Protocol ([[CWP]]) runtime embedding: the proposed [model-operation boundary](../../cwp/memos/model-operations-proposal.md) does not implement grants, invocation records, streaming, or cancellation. The ABI remains experimental.

## Verification

- Test callback success, missing bindings, and host errors.
- Exercise the Python CWR interface and both adapters, including a real assessment.
- Save and reopen a correction with its original classification.
- Verify the standalone Rust host against each adapter.
- Record runtime and provider limitations.
